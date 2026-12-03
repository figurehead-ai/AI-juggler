//! ADR-0042 §9's one-day synthetic fleet, replayed on a fake clock from
//! 7:00 AM to 8:00 PM through the report's real trigger state. Generic
//! names only: projects api, web-app and docs; three Accounts; seven
//! agents. About 120 turns ending, two failures and one crash, an L3 at
//! 10:40, an L2 left unanswered at 2:10 PM, Account 2 out at 3:05 PM, nine
//! tasks closed and one linked pull request merged, a quiet hour over
//! lunch and a burst of 15 finishes within 4 minutes.
//!
//! Each report the triggers make is written by a [`Drafter`] (a fake in
//! the unit tests, Apple's model in the real-model gate) and kept on an
//! in-memory store, with the seed it was written from.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fixture: a failed step fails the test"
)]

use std::collections::BTreeMap;

use jiff::tz::TimeZone;
use juggler_core::storage::Storage;

use super::check::Scope;
use super::writer::{Drafter, Seed, Written, write};
use crate::features::ai::memory::RedactionSecrets;
use crate::features::ai::tools::Row;
use crate::features::bot::dto::{BotRowKind, BotState};
use crate::features::bot::world::tests_support::row;
use crate::features::digest::rollup::{DigestInfo, DigestLineInfo};
use crate::features::digest::scheduler::{Due, Heard, Prefs, Scheduler};

pub const MIN: i64 = 60_000;
pub const HOUR: i64 = 60 * MIN;
/// The replayed day's midnight (UTC; the fixture's zone is UTC).
pub const DAY: i64 = 400 * 24 * HOUR;

/// The seven agents: (session id, name, project id, Account folder).
pub const AGENTS: [(&str, &str, &str, &str); 7] = [
    ("a1", "Port the settings parser", "p-api", "acct-1"),
    ("a2", "Fix the login redirect", "p-web", "acct-1"),
    ("a3", "Cart endpoints", "p-api", "acct-2"),
    ("a4", "Docs search", "p-docs", "acct-3"),
    ("a5", "Weekly notes", "p-docs", "acct-3"),
    ("a6", "Release checks", "p-web", "acct-2"),
    ("a7", "Billing webhooks", "p-api", "acct-2"),
];

/// The project names, by id.
pub fn project_name(id: &str) -> &'static str {
    match id {
        "p-api" => "api",
        "p-web" => "web-app",
        _ => "docs",
    }
}

/// What happens at a minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A turn ended well.
    Turn,
    /// A turn's tests failed (a change, not a stop).
    TestsFailed,
    /// The session failed: L3.
    Failed,
    /// It crashed and was started again.
    Crashed,
    /// It asks the user: L2.
    Asks,
    /// Its Account is out.
    Out,
    /// A task it held was closed.
    TaskDone,
    /// A linked pull request was merged.
    Merged,
    /// It finished (its session done).
    Finished,
}

/// The day's events, in order: (minute of the day, agent index, event).
#[must_use]
pub fn timeline() -> Vec<(i64, usize, Event)> {
    let mut out = Vec::new();
    // Turns: every agent ends one about every 45 minutes, offset by its
    // place, from 7:10 to 7:00 PM, none over the lunch hour.
    for (i, _) in AGENTS.iter().enumerate() {
        let mut at = 7 * 60 + 10 + i64::try_from(i).unwrap() * 6;
        while at < 19 * 60 {
            if !(12 * 60..13 * 60).contains(&at) {
                out.push((at, i, Event::Turn));
            }
            at += 45;
        }
    }
    out.extend([
        (9 * 60 + 30, 3, Event::TestsFailed),
        (10 * 60 + 40, 0, Event::Failed),
        (11 * 60 + 15, 2, Event::Crashed),
        (14 * 60 + 10, 1, Event::Asks),
        (15 * 60 + 5, 6, Event::Out),
        (16 * 60 + 30, 5, Event::Merged),
        (16 * 60 + 45, 3, Event::TestsFailed),
    ]);
    for (n, at) in [
        8 * 60 + 20,
        9 * 60 + 50,
        10 * 60 + 5,
        11 * 60 + 30,
        13 * 60 + 40,
        14 * 60 + 55,
        15 * 60 + 40,
        16 * 60 + 10,
        18 * 60 + 15,
    ]
    .iter()
    .enumerate()
    {
        out.push((*at, n % 7, Event::TaskDone));
    }
    // The burst: 15 finishes within 4 minutes, from 5:00 PM.
    for k in 0..15_i64 {
        out.push((
            17 * 60 + k * 4 / 15,
            usize::try_from(k).unwrap() % 7,
            Event::Turn,
        ));
    }
    out.push((18 * 60 + 40, 4, Event::Finished));
    out.sort_by_key(|(at, i, _)| (*at, *i));
    out
}

/// What the trigger state hears of an event.
const fn heard(event: Event) -> Heard {
    match event {
        Event::Turn => Heard::Progress(crate::features::digest::scheduler::POINTS_TURN),
        Event::TaskDone => Heard::Progress(crate::features::digest::scheduler::POINTS_TASK),
        Event::Merged => Heard::Progress(crate::features::digest::scheduler::POINTS_MERGED),
        Event::Finished => Heard::Progress(crate::features::digest::scheduler::POINTS_SESSION),
        Event::Failed | Event::Crashed | Event::Out => Heard::Stopped,
        Event::Asks => Heard::Need { cared: false },
        Event::TestsFailed => Heard::Change,
    }
}

/// An agent's state after an event.
const fn state_after(event: Event, was: BotState) -> BotState {
    match event {
        Event::Failed => BotState::Failed,
        Event::Asks => BotState::AsksYou,
        Event::Out => BotState::Limit,
        Event::Crashed | Event::Turn | Event::TestsFailed => match was {
            BotState::Failed | BotState::AsksYou | BotState::Limit => was,
            _ => BotState::Working,
        },
        Event::Finished => BotState::Finished,
        Event::TaskDone | Event::Merged => was,
    }
}

/// One report the day made: its seed and how it ended.
#[derive(Clone, Debug)]
pub struct Made {
    /// What it was written from.
    pub seed: Seed,
    /// Its id.
    pub id: String,
    /// How it ended.
    pub written: Written,
}

/// What a day's replay asks for.
#[derive(Clone, Debug, Default)]
pub struct Day {
    /// The stated scope.
    pub scope: Scope,
    /// No report before this hour (active hours), when set.
    pub not_before_hour: Option<i64>,
    /// "More on failures".
    pub more_on_failures: bool,
    /// The preferences' lines in the writer's instructions.
    pub prefs_lines: Vec<String>,
    /// The cared-about projects.
    pub cared: Vec<String>,
    /// The day, as days after [`DAY`].
    pub day: i64,
}

fn rows(agents: &[String], states: &BTreeMap<usize, (BotState, i64)>, scope: &Scope) -> Vec<Row> {
    AGENTS
        .iter()
        .enumerate()
        .filter(|(_, (id, ..))| agents.iter().any(|a| a == id))
        .map(|(i, (id, name, project, _))| {
            let (state, at) = states.get(&i).copied().unwrap_or((BotState::Working, DAY));
            let mut r = row(BotRowKind::Session, name, Some(state));
            r.id = (*id).to_owned();
            r.project_id = Some((*project).to_owned());
            r.project = Some(project_name(project).to_owned());
            r.at_ms = Some(at);
            r
        })
        .filter(|r| scope.holds(r))
        .collect()
}

fn needs(rows: &[Row], end_ms: i64) -> DigestInfo {
    let lines = rows
        .iter()
        .filter_map(|r| {
            let (state, level) = match r.state? {
                BotState::Failed => ("failed", 3),
                BotState::AsksYou => ("asks", 2),
                BotState::Limit => ("limit", 2),
                BotState::Stuck => ("stuck", 2),
                _ => return None,
            };
            Some(DigestLineInfo {
                session_id: r.id.clone(),
                name: r.title.clone(),
                level,
                state: state.to_owned(),
                at_ms: r.at_ms.unwrap_or(end_ms),
                ..DigestLineInfo::default()
            })
        })
        .collect();
    DigestInfo {
        end_ms,
        lines,
        ..DigestInfo::default()
    }
}

/// Replays the day through the trigger state, writing each report due
/// with `drafter` onto `storage`.
pub fn replay(storage: &Storage, drafter: &dyn Drafter, day: &Day) -> Vec<Made> {
    let base = DAY + day.day * 24 * HOUR;
    let events = timeline();
    let mut scheduler = Scheduler::new(Prefs::default());
    let mut states: BTreeMap<usize, (BotState, i64)> = BTreeMap::new();
    let mut made = Vec::new();
    let mut at = 0;
    for minute in 7 * 60..=20 * 60 {
        let now = base + minute * MIN;
        while at < events.len() && events[at].0 == minute {
            let (_, i, event) = events[at];
            let was = states.get(&i).map_or(BotState::Working, |s| s.0);
            states.insert(i, (state_after(event, was), now));
            scheduler.heard(AGENTS[i].0, heard(event), now);
            at += 1;
        }
        // The answer to the 2:10 PM question never comes; the L3 is left.
        scheduler.set_quiet(
            day.not_before_hour
                .filter(|h| minute < h * 60)
                .map(|h| base + h * HOUR),
        );
        if [9 * 60, 13 * 60, 18 * 60].contains(&minute) {
            scheduler.slot(now);
        }
        let Some(due) = scheduler.take(now, base) else {
            continue;
        };
        let seed = seed(&due, &states, day, now);
        let id = format!("d{}-{}", day.day, made.len());
        let written = write(
            storage,
            drafter,
            &seed,
            &TimeZone::UTC,
            &RedactionSecrets,
            &id,
            now,
        )
        .unwrap();
        made.push(Made { seed, id, written });
    }
    made
}

fn seed(due: &Due, states: &BTreeMap<usize, (BotState, i64)>, day: &Day, now: i64) -> Seed {
    let rows = rows(&due.agents, states, &day.scope);
    Seed {
        due: due.clone(),
        rollup: needs(&rows, now),
        rows,
        scope: day.scope.clone(),
        more_on_failures: day.more_on_failures,
        sentences: 3,
        prefs_lines: day.prefs_lines.clone(),
        cared: day.cared.clone(),
        digest_subject: None,
        folders: AGENTS
            .iter()
            .map(|(id, _, _, folder)| ((*id).to_owned(), (*folder).to_owned()))
            .collect(),
    }
}

/// Every shown sentence cites only its own report's records (zero
/// invented facts is structural: each passed Bot's check and the
/// report's). The cites outside, by report.
#[must_use]
pub fn cites_outside(storage: &Storage, made: &[Made]) -> Vec<String> {
    let mut out = Vec::new();
    for m in made {
        let Some(kept) = storage.bot_reports().get(&m.id).unwrap() else {
            continue;
        };
        let cites: Vec<super::writer::ReportCite> =
            serde_json::from_str(&kept.cites).unwrap_or_default();
        for cite in cites {
            if !m.seed.rows.iter().any(|r| r.id == cite.id) {
                out.push(format!("{}: {}", m.id, cite.id));
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "fleet_tests.rs"]
mod tests;
