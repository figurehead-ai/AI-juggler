//! The full shape of a scheduled report (9 AM, 1 PM, 6 PM; ADR-0042 §1,
//! amended 2026-12-03 to the approved mock's morning report): an opening
//! with the window's totals across the user's Apps ("Since 9:00 AM, 4
//! sessions moved forward across “Work Max” and “Personal”: 2 finished
//! and 3 closed a task, while 1 needs you"), one line a project with its
//! outcomes, then a runway line when an Account is out or low. Three to
//! five sentences, each true of its records by construction, each written
//! by the model from its line and checked like any other. Progress over two
//! records or more takes it too; a report an Important event or a return
//! fired stays short: one sentence a record ([`super::single`]).

use jiff::tz::TimeZone;

use super::outcome::{Outcome, join, tallies};
use super::writer::Seed;
use crate::features::ai::tools::Row;
use crate::features::digest::scheduler::Trigger;

/// The most sentences the full shape writes.
pub const FULL_MAX: usize = 5;

/// The most project lines.
const PROJECTS_MAX: usize = 3;

/// The most records one project line names.
const NAMED_MAX: usize = 3;

/// One outline line: its sentence and the records it rests on (1-based,
/// as the records are numbered for the model).
pub type Line = (String, Vec<u32>);

/// The report takes the full shape: a time of day's report, or one that
/// progress fired over at least two records (a lot got done), and the
/// user didn't ask for one sentence. An Important event's or a return's
/// stays short.
#[must_use]
pub fn full(seed: &Seed) -> bool {
    let wide = match seed.due.trigger {
        Trigger::Scheduled => true,
        Trigger::Progress => seed.news().len() >= 2,
        _ => false,
    };
    wide && seed.sentences > 1
}

/// The records whose Account is out or low, in scope, that the news
/// doesn't already hold: the runway line's.
#[must_use]
pub fn runway_records<'s>(seed: &'s Seed, news: &[(Outcome, Row)]) -> Vec<&'s Outcome> {
    let mut out: Vec<&Outcome> = seed
        .outcomes
        .iter()
        .filter(|o| o.state == "limit" || o.runway_left.is_some())
        .filter(|o| seed.in_scope(&o.id))
        .filter(|o| !news.iter().any(|(n, _)| n.id == o.id))
        .collect();
    // An Account that is out before one running low.
    out.sort_by_key(|o| u8::from(o.state != "limit"));
    out.truncate(1);
    out
}

/// The outline of a full report over `records` (numbered from 1).
#[must_use]
pub fn outline(seed: &Seed, records: &[(Outcome, Row)], zone: &TimeZone) -> Vec<Line> {
    let mut out = Vec::new();
    let news: Vec<(u32, &Outcome)> = (1_u32..)
        .zip(records)
        .filter(|(_, (o, _))| o.is_news())
        .map(|(n, (o, _))| (n, o))
        .collect();
    if let Some(line) = opening(seed, &news, zone) {
        out.push(line);
    }
    out.extend(projects(&news));
    let mut lines: Vec<Line> = out.into_iter().take(FULL_MAX - 1).collect();
    if let Some(line) = runway(records) {
        lines.push(line);
    }
    lines
}

/// "Since 9:00 AM, 4 sessions moved forward across “Work Max” and
/// “Personal”: 2 finished and 3 closed a task, while 1 needs you."
fn opening(seed: &Seed, news: &[(u32, &Outcome)], zone: &TimeZone) -> Option<Line> {
    // The records that moved forward: a need alone is its needs line's.
    let news: Vec<(u32, &Outcome)> = news
        .iter()
        .filter(|(_, o)| tallies(&[*o]).iter().sum::<usize>() > 0)
        .copied()
        .collect();
    let of: Vec<&Outcome> = news.iter().map(|(_, o)| *o).collect();
    let [finished, closed, failing, merged, restarted] = tallies(&of);
    let plural = |n: usize, one: &str, many: &str| {
        if n == 1 {
            format!("1 {one}")
        } else {
            format!("{n} {many}")
        }
    };
    let mut parts: Vec<String> = Vec::new();
    if finished > 0 {
        parts.push(format!("{finished} finished"));
    }
    if closed > 0 {
        parts.push(plural(closed, "closed a task", "closed tasks"));
    }
    if failing > 0 {
        parts.push(format!("{failing} had failing tests"));
    }
    if merged > 0 {
        parts.push(plural(
            merged,
            "had a pull request merged",
            "had pull requests merged",
        ));
    }
    if restarted > 0 {
        parts.push(format!("{restarted} restarted after a crash"));
    }
    if parts.is_empty() {
        return None;
    }
    let mut accounts: Vec<String> = Vec::new();
    for account in of.iter().filter_map(|o| o.account.as_deref()) {
        let quoted = format!("\u{201c}{account}\u{201d}");
        if !accounts.contains(&quoted) {
            accounts.push(quoted);
        }
    }
    let across = match accounts.len() {
        0 => String::new(),
        1 => format!(" in {}", accounts[0]),
        _ => {
            let names: Vec<&str> = accounts.iter().map(String::as_str).collect();
            format!(" across {}", join(&names))
        }
    };
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    let needs = match seed.needs().len() {
        0 => String::new(),
        1 => ", while 1 needs you".to_owned(),
        n => format!(", while {n} need you"),
    };
    let sessions = if of.len() == 1 { "session" } else { "sessions" };
    Some((
        format!(
            "Since {}, {} {sessions} moved forward{across}: {}{needs}.",
            since(seed.due.start_ms, seed.due.end_ms, zone),
            of.len(),
            join(&parts)
        ),
        news.iter().map(|(n, _)| *n).collect(),
    ))
}

/// A project's records, by their numbers.
type Group<'o> = (Option<&'o str>, Vec<(u32, &'o Outcome)>);

/// One line a project, in the records' order: "In “api”, “Port the
/// settings parser” closed a task, with all 148 tests passing, and “Cart
/// endpoints” restarted after a crash."
fn projects(news: &[(u32, &Outcome)]) -> Vec<Line> {
    let mut groups: Vec<Group<'_>> = Vec::new();
    for (n, o) in news {
        let project = o.project.as_deref();
        match groups.iter_mut().find(|(p, _)| *p == project) {
            Some((_, group)) => group.push((*n, o)),
            None => groups.push((project, vec![(*n, o)])),
        }
    }
    groups
        .into_iter()
        .take(PROJECTS_MAX)
        .filter_map(|(project, mut group)| {
            group.truncate(NAMED_MAX);
            let one = group.len() == 1;
            let said: Vec<String> = group
                .iter()
                .filter_map(|(_, o)| Some(format!("\u{201c}{}\u{201d} {}", o.name, o.clause(one)?)))
                .collect();
            if said.is_empty() {
                return None;
            }
            let said = clauses(&said);
            let text = match project {
                Some(p) => format!("In \u{201c}{p}\u{201d}, {said}."),
                None => format!("{said}."),
            };
            Some((text, group.iter().map(|(n, _)| *n).collect()))
        })
        .collect()
}

/// Clauses joined: "a and b", or "a, with x, and b" when a clause holds
/// a comma of its own.
fn clauses(said: &[String]) -> String {
    let parts: Vec<&str> = said.iter().map(String::as_str).collect();
    if parts.len() < 2 || !parts.iter().any(|p| p.contains(',')) {
        return join(&parts);
    }
    let (last, rest) = parts.split_last().unwrap_or((&"", &[]));
    format!("{}, and {last}", rest.join(", "))
}

/// "“Work Max” is out of usage: “Billing webhooks” reached its usage
/// limit." or "“Personal” is running low, with 12% left."
fn runway(records: &[(Outcome, Row)]) -> Option<Line> {
    let (n, o) = (1_u32..)
        .zip(records)
        .map(|(n, (o, _))| (n, o))
        .filter(|(_, o)| o.state == "limit" || o.runway_left.is_some())
        .min_by_key(|(_, o)| u8::from(o.state != "limit"))?;
    let text = match (o.state.as_str(), o.account.as_deref(), o.runway_left) {
        ("limit", Some(account), _) => format!(
            "\u{201c}{account}\u{201d} is out of usage: \u{201c}{}\u{201d} reached its usage limit.",
            o.name
        ),
        ("limit", None, _) => format!("\u{201c}{}\u{201d} reached its usage limit.", o.name),
        (_, Some(account), Some(left)) => {
            format!("\u{201c}{account}\u{201d} is running low, with {left}% left.")
        }
        (_, None, Some(left)) => format!(
            "\u{201c}{}\u{201d} runs on an Account running low, with {left}% left.",
            o.name
        ),
        _ => return None,
    };
    Some((text, vec![n]))
}

/// "9:00 AM" for a window that began today, "yesterday" before.
fn since(start_ms: i64, end_ms: i64, zone: &TimeZone) -> String {
    let day = crate::features::digest::clock::day_start(end_ms, zone);
    if start_ms < day {
        return "yesterday".to_owned();
    }
    crate::features::schedule::trigger::local(start_ms, zone).map_or_else(
        || "the last report".to_owned(),
        |dt| {
            let hour = dt.hour();
            let twelve = match hour % 12 {
                0 => 12,
                h => h,
            };
            let half = if hour < 12 { "AM" } else { "PM" };
            format!("{twelve}:{:02} {half}", dt.minute())
        },
    )
}
