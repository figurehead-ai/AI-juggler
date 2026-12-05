//! The full shape of a scheduled report (9 AM, 1 PM, 6 PM; ADR-0042 §1,
//! amended 2026-12-03 to the approved mock's morning report): an opening
//! with the window's totals across the user's Apps ("Since 9:00 AM, 4
//! sessions moved forward across “Work Max” and “Personal”: 2 finished
//! and 3 closed a task, while 1 needs you"), one line a project with its
//! outcomes, then a runway line when an Account is out or low (none when
//! the user skips usage posts). Three to five sentences, each true of its
//! records by construction, each written by the model from its line's
//! facts and checked like any other. A session that needs the user now is
//! counted among the needs, never as "moved forward". Progress over two
//! records or more takes it too; a report an Important event or a return
//! fired stays short: one sentence a record ([`super::single`]).

use jiff::tz::TimeZone;

use super::outcome::{Facts, Outcome, join, opener, pick, quote, tallies};
use super::writer::Seed;
use crate::features::ai::tools::Row;
use crate::features::digest::scheduler::Trigger;

/// The most sentences the full shape writes.
pub const FULL_MAX: usize = 5;

/// The most project lines.
const PROJECTS_MAX: usize = 3;

/// The most records one project line names.
const NAMED_MAX: usize = 3;

/// One report line: the sentence code writes for it (true of its records
/// by construction: what a model's sentence falls back to), the records
/// it rests on (1-based, as they are numbered for the model), and its
/// facts, which the model writes its own sentence from (2026-12-04: given
/// a draft sentence, Apple's model kept its clause order, so every line
/// read alike).
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Code's sentence.
    pub text: String,
    /// Its records.
    pub cites: Vec<u32>,
    /// What the model is told of it; none: code's sentence is shown as
    /// it stands (the runway line).
    pub facts: Facts,
}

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

/// The user skips usage posts (an observed "dislikes", §7): no runway
/// line. An Account out of usage still leads as its needs line (a need,
/// never a usage post), and a session at its limit still says so when it
/// is told for other news.
fn usage_skipped(seed: &Seed) -> bool {
    seed.dislikes.iter().any(|d| d == "usage")
}

/// The records whose Account is out or low, in scope, that the news
/// doesn't already hold: the runway line's.
#[must_use]
pub fn runway_records<'s>(seed: &'s Seed, news: &[(Outcome, Row)]) -> Vec<&'s Outcome> {
    if usage_skipped(seed) {
        return Vec::new();
    }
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
    let mut used = seed.openers.clone();
    if let Some(line) = opening(seed, &news, zone) {
        used.push(opener(&line.text));
        out.push(line);
    }
    out.extend(projects(&news, seed.due.end_ms / 60_000, &mut used));
    let mut lines: Vec<Line> = out.into_iter().take(FULL_MAX - 1).collect();
    if let Some(line) = runway(records).filter(|_| !usage_skipped(seed)) {
        lines.push(line);
    }
    lines
}

/// "Since 9:00 AM, 4 sessions moved forward across “Work Max” and
/// “Personal”: 2 finished and 3 closed a task, while 1 needs you." Only
/// over two sessions or more.
fn opening(seed: &Seed, news: &[(u32, &Outcome)], zone: &TimeZone) -> Option<Line> {
    // The records that moved forward. A session that needs the user now
    // is counted only among the needs, whatever else it did (its project
    // line says both).
    let news: Vec<(u32, &Outcome)> = news
        .iter()
        .filter(|(_, o)| !o.is_need() && tallies(&[*o]).iter().sum::<usize>() > 0)
        .copied()
        .collect();
    // One session's opening would only say again what its project line
    // says (the needs lines already lead with the needs).
    if news.len() < 2 {
        return None;
    }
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
        let quoted = quote(account);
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
    let joined: Vec<&str> = parts.iter().map(String::as_str).collect();
    let need = seed.needs().len();
    let needs = match need {
        0 => String::new(),
        1 => ", while 1 needs you".to_owned(),
        n => format!(", while {n} need you"),
    };
    let sessions = if of.len() == 1 { "session" } else { "sessions" };
    let from = since(seed.due.start_ms, seed.due.end_ms, zone);
    let text = format!(
        "Since {from}, {} {sessions} moved forward{across}: {}{needs}.",
        of.len(),
        join(&joined)
    );
    let mut facts: Facts = vec![
        ("since", from.into()),
        ("sessions moved forward", of.len().into()),
    ];
    if !accounts.is_empty() {
        facts.push(("accounts", accounts.into()));
    }
    // Each part with its noun, so the model's sentence keeps it ("1
    // session had a pull request merged", never "1 had ...").
    let parts: Vec<String> = parts
        .iter()
        .map(|p| match p.split_once(' ') {
            Some(("1", rest)) => format!("1 session {rest}"),
            Some((n, rest)) => format!("{n} sessions {rest}"),
            None => p.clone(),
        })
        .collect();
    facts.push(("of them", parts.into()));
    if need > 0 {
        facts.push(("sessions that need you", need.into()));
    }
    Some(Line {
        text,
        cites: news.iter().map(|(n, _)| *n).collect(),
        facts,
    })
}

/// A project's records, by their numbers.
type Group<'o> = (Option<&'o str>, Vec<(u32, &'o Outcome)>);

/// One line a project, in the records' order: "In “api”, “Port the
/// settings parser” finished, with all 148 tests passing and 12 files
/// changed, and “Cart endpoints” restarted after a crash."
fn projects(news: &[(u32, &Outcome)], minute: i64, used: &mut Vec<String>) -> Vec<Line> {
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
            // One session's line is its own sentence, started with the
            // opener the day has used least; several are told "In “api”,
            // ...".
            if let [(n, o)] = group.as_slice() {
                let (text, begin) = pick(o, used, minute)?;
                return Some(Line {
                    text,
                    cites: vec![*n],
                    facts: o.led_facts(begin),
                });
            }
            let said: Vec<String> = group
                .iter()
                .filter_map(|(_, o)| Some(format!("{} {}", quote(&o.name), o.clause()?)))
                .collect();
            if said.is_empty() {
                return None;
            }
            let said = clauses(&said);
            let text = match project {
                Some(p) => format!("In {}, {said}.", quote(p)),
                None => format!("{said}."),
            };
            let mut facts: Facts = Vec::new();
            if let Some(p) = project {
                facts.push(("begin with", format!("In {},", quote(p)).into()));
                used.push("in _".to_owned());
            }
            if let Some(p) = project {
                facts.push(("project", quote(p).into()));
            }
            let sessions: Vec<serde_json::Value> = group
                .iter()
                .map(|(_, o)| {
                    let mut one = o.facts();
                    one.retain(|(k, _)| *k != "project");
                    serde_json::Value::Object(
                        one.into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
                    )
                })
                .collect();
            facts.push(("sessions", sessions.into()));
            Some(Line {
                text,
                cites: group.iter().map(|(n, _)| *n).collect(),
                facts,
            })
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
    let session = quote(&o.name);
    // Code's words only, never the model's: given its facts, Apple's model
    // mixed the Account and the session up ("For “Account 2” in “Billing
    // webhooks”, it reached its usage limit"). A line without facts isn't
    // sent.
    let text = match (o.state.as_str(), o.account.as_deref(), o.runway_left) {
        ("limit", Some(account), _) => format!(
            "{} is out of usage: {session} reached its usage limit.",
            quote(account)
        ),
        ("limit", None, _) => format!("{session} reached its usage limit."),
        (_, Some(account), Some(left)) => {
            format!("{} is running low, with {left}% left.", quote(account))
        }
        (_, None, Some(left)) => {
            format!("{session} runs on an Account running low, with {left}% left.")
        }
        _ => return None,
    };
    Some(Line {
        text,
        cites: vec![n],
        facts: Vec::new(),
    })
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
