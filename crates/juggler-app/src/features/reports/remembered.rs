//! What Bot remembers of a report's window (`bot-memory-v2.md` §10a
//! "Reports and briefings", 0.5.10, AJ-E3885): a briefing's "what
//! changed" reads the window's **Events**, and its "is this new?" reads
//! their **Patterns** (the first time, or the 7th since 1 Dec), through
//! the one memory API ([`crate::features::ai::world::memories`]).
//!
//! - **Named facts, counted by code:** each line is the event's own
//!   sentence with its count and day, then its pattern's count, days and
//!   start ("Account “Work” hit its usage limit 3 times on Thursday; 7
//!   times on 5 days since 1 Dec in all", or "; the first time"). Its
//!   numbers go with the record it is about ([`Remembered::numbers`]), so
//!   the report's check lets a sentence say them, and no other number.
//! - **On the records they are about:** an event about a session, its
//!   project or its Account goes on that session's outcome as a fact
//!   ([`attach`]), at most [`PER_RECORD`] each, the strongest first.
//! - **Never the report's own:** an event the reports module writes (an
//!   agent's progress note) is the note itself, quoted as the agent's
//!   words; it isn't told twice.

use std::collections::HashMap;
use std::sync::Arc;

use gyrus::NodeRow;
use jiff::tz::TimeZone;
use serde_json::Value;

use super::outcome::Outcome;
use crate::features::ai::tools::Row;
use crate::features::ai::world::event::{int, text};
use crate::features::ai::world::memories::{self, Repeat};
use crate::features::ai::world::outcome_reason::{day_month, event_line};
use crate::features::ai::world::pack::{self, Source};
use crate::state::AppState;

/// The most remembered facts one record carries.
pub const PER_RECORD: usize = 2;
/// The most events one report reads.
pub const EVENTS_READ: usize = 200;
/// The module whose own events a report doesn't retell.
const OWN: &str = "reports";

/// One remembered fact for a record: its line and the numbers it says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Remembered {
    /// The line, in code's words.
    pub line: String,
    /// The numbers the line holds (a sentence may say them).
    pub numbers: Vec<usize>,
}

/// An event of the window, said, with the entities it involves.
#[derive(Clone, Debug, PartialEq)]
pub struct Recalled {
    /// Its subject and every role's entity key.
    pub involves: Vec<String>,
    /// How strong one is (the event kind's importance): the strongest
    /// lead.
    pub importance: f32,
    /// The fact.
    pub remembered: Remembered,
}

/// The window's `events` as [`Recalled`] facts: each with its pattern's
/// first time or repeat since `since_ms` (`pattern_of` reads a pattern's
/// props by key), every entity said by `name_of`. An event that can't be
/// said whole, or that the reports module wrote itself, is left out.
#[must_use]
pub fn recall(
    events: &[NodeRow],
    pattern_of: &dyn Fn(&str) -> Option<Value>,
    name_of: &dyn Fn(&str) -> Option<String>,
    (since_ms, now_ms): (i64, i64),
    zone: &TimeZone,
) -> Vec<Recalled> {
    let mut out = Vec::new();
    for row in events {
        let Some(kind) = text(&row.props, "event").and_then(pack::event) else {
            continue;
        };
        if kind.sources.contains(&Source::Module(OWN)) {
            continue;
        }
        let Some(said) = event_line(&row.props, name_of, now_ms, zone) else {
            continue;
        };
        let count = int(&row.props, "count");
        let mut numbers = vec![count];
        let pattern = text(&row.props, crate::features::ai::world::gate::PATTERN)
            .map(str::to_owned)
            .or_else(|| text(&row.props, "subject").and_then(|s| pack::pattern_key(kind.name, s)))
            .and_then(|key| pattern_of(&key));
        let repeat = pattern.as_ref().map(|p| memories::repeat(p, since_ms));
        let today = jiff::Timestamp::from_millisecond(now_ms)
            .ok()
            .map(|t| t.to_zoned(zone.clone()).date());
        let line = match (repeat, today) {
            (Some(Repeat::New), _) => format!("{said}; the first time"),
            (
                Some(Repeat::Again {
                    count: all,
                    days,
                    first_ms,
                }),
                Some(today),
            ) => {
                let since = jiff::Timestamp::from_millisecond(first_ms)
                    .ok()
                    .map(|t| day_month(t.to_zoned(zone.clone()).date(), today));
                match since {
                    Some(since) => {
                        numbers.extend([all, days]);
                        let on = if days == 1 {
                            "on 1 day".to_owned()
                        } else {
                            format!("on {days} days")
                        };
                        format!(
                            "{said}; {} {on} since {since} in all",
                            pack::times_words(u64::try_from(all).unwrap_or(0))
                        )
                    }
                    None => said,
                }
            }
            _ => said,
        };
        let mut involves: Vec<String> = text(&row.props, "subject")
            .map(str::to_owned)
            .into_iter()
            .collect();
        if let Some(roles) = row.props.get("roles").and_then(Value::as_object) {
            for key in roles.values().filter_map(Value::as_str) {
                if !involves.iter().any(|k| k == key) {
                    involves.push(key.to_owned());
                }
            }
        }
        out.push(Recalled {
            involves,
            importance: kind.importance,
            remembered: Remembered {
                line,
                numbers: numbers
                    .into_iter()
                    .filter_map(|n| usize::try_from(n).ok())
                    .collect(),
            },
        });
    }
    out.sort_by(|a, b| b.importance.total_cmp(&a.importance));
    out
}

/// The entity keys a session's record stands for: its own, its
/// project's, its App's Account (by the identity step's aliases).
fn keys_of(row: &Row, key_of: &dyn Fn(&str, &str) -> Option<String>) -> Vec<String> {
    let mut out = Vec::new();
    for (kind, id) in [
        (SESSION, Some(row.id.as_str())),
        (PROJECT, row.project_id.as_deref()),
        (ACCOUNT, row.app_id.as_deref()),
    ] {
        if let Some(key) = id.and_then(|id| key_of(kind, id)) {
            out.push(key);
        }
    }
    out
}

/// The entity kinds a session's record names (the registry's rows; their
/// keys come from the identity step).
const SESSION: &str = "session";
/// See [`SESSION`].
const PROJECT: &str = "project";
/// See [`SESSION`].
const ACCOUNT: &str = "account";

/// Each outcome given the remembered facts about its record (`rows`, by
/// id): at most [`PER_RECORD`], the strongest first.
pub fn attach(
    outcomes: &mut [Outcome],
    rows: &[Row],
    recalled: &[Recalled],
    key_of: &dyn Fn(&str, &str) -> Option<String>,
) {
    let by_id: HashMap<&str, &Row> = rows.iter().map(|r| (r.id.as_str(), r)).collect();
    for outcome in outcomes {
        let Some(row) = by_id.get(outcome.id.as_str()) else {
            continue;
        };
        let keys = keys_of(row, key_of);
        outcome.remembered = recalled
            .iter()
            .filter(|r| r.involves.iter().any(|k| keys.contains(k)))
            .take(PER_RECORD)
            .map(|r| r.remembered.clone())
            .collect();
    }
}

/// [`recall`] and [`attach`] on the app's store, for the window
/// `(start, end)`: nothing when the world model isn't there yet.
pub fn remember_into(
    state: &Arc<AppState>,
    world: Option<&crate::features::bot::world::World>,
    window: (i64, i64),
    rows: &[Row],
    outcomes: &mut [Outcome],
) {
    let (Some(world), Ok(storage)) = (world, state.storage.lock()) else {
        return;
    };
    let reader = storage.world();
    if !reader.installed() {
        return;
    }
    let events = memories::happened(&reader, window, EVENTS_READ);
    if events.is_empty() {
        return;
    }
    let zone = crate::features::schedule::zone::local();
    let name_of = |key: &str| memories::name_of(&storage, world, key);
    let pattern_of = |key: &str| reader.node(key).ok().flatten().map(|row| row.props);
    let recalled = recall(&events, &pattern_of, &name_of, (window.0, window.1), &zone);
    let identity = crate::features::ai::world::identity::Identity::load(&storage);
    attach(outcomes, rows, &recalled, &|kind, id| {
        identity.key(kind, id)
    });
}

#[cfg(test)]
#[path = "remembered_tests.rs"]
mod tests;
