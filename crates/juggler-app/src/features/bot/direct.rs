//! 0.5.5 J22 (the capability matrix's last misses, 2026-12-03): two
//! questions code answers itself, the model saying code's sentence:
//!
//! - **"When did my last task change?"**: the kind's newest change from
//!   its rows, said as a time ("“Sign the build” changed last, at 7:44
//!   PM."); a pool's last change is its newest task's, else when it was
//!   made.
//! - **"Find the task called web."**: the kind's names searched for the
//!   name; the matches named, or plainly "No task is called “web”."
//!
//! Like a count, the reply is shown only when it says code's sentence: its
//! names, its time, nothing else (`check`).

use super::dto::{BotLang, BotRowInfo, BotRowKind};
use super::world::World;
use crate::features::ai::kinds::{self, Kind};

/// Code's answer: the rows it rests on and the sentence.
#[derive(Clone, Debug, PartialEq)]
pub struct Direct {
    /// The rows the sentence names (cited by their places).
    pub rows: Vec<BotRowInfo>,
    /// Code's sentence.
    pub sentence: String,
}

fn rows_of(world: &World, kind: Kind) -> Option<&[BotRowInfo]> {
    Some(match kind {
        Kind::Session => &world.sessions,
        Kind::Task => &world.tasks,
        Kind::Pool => &world.pools,
        Kind::Account => &world.accounts,
        _ => return None,
    })
}

/// The kind's English noun, one or many.
fn noun(kind: Kind, many: bool) -> &'static str {
    kinds::spec(kind).noun(if many { 2 } else { 1 }, BotLang::En)
}

/// The one kind a question asks about, when it has rows.
fn kind_of(question: &str) -> Option<Kind> {
    match kinds::asked(&super::check::words(question)).as_slice() {
        [kind]
            if matches!(
                kind,
                Kind::Session | Kind::Task | Kind::Pool | Kind::Account
            ) =>
        {
            Some(*kind)
        }
        _ => None,
    }
}

/// "7:44 PM today", "7:44 PM yesterday", "7:44 PM on 1 Dec", in this
/// computer's own time zone (the gate's run said UTC from the clock's
/// offset, which a test clock doesn't hold).
#[must_use]
pub fn time_words(at_ms: i64, now_ms: i64) -> String {
    let zone = crate::features::schedule::zone::local();
    let zoned = |ms: i64| {
        jiff::Timestamp::from_millisecond(ms)
            .ok()
            .map(|t| t.to_zoned(zone.clone()))
    };
    let (Some(at), Some(now)) = (zoned(at_ms), zoned(now_ms)) else {
        return String::new();
    };
    let h = i64::from(at.hour());
    let (h12, half) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    let clock = format!("{h12}:{:02} {half}", at.minute());
    let days = at
        .date()
        .until(now.date())
        .map_or(i32::MAX, |span| span.get_days());
    match days {
        0 => format!("{clock} today"),
        1 => format!("{clock} yesterday"),
        _ => format!("{clock} on {} {}", at.day(), month(at.month())),
    }
}

fn month(m: i8) -> &'static str {
    [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .get(usize::try_from(m - 1).unwrap_or(0))
    .copied()
    .unwrap_or("")
}

/// A pool's last change: its newest task's, else when it was made.
fn last_change(row: &BotRowInfo, world: &World) -> Option<i64> {
    if row.kind != BotRowKind::Pool {
        return row.at_ms;
    }
    world
        .tasks
        .iter()
        .filter(|t| t.pool_id.as_deref() == Some(row.id.as_str()))
        .filter_map(|t| t.at_ms)
        .chain(row.at_ms)
        .max()
}

/// One record of a kind as a which, when or find question reads it: its
/// name, its row when it has one (to cite), and when it last changed.
struct Record {
    name: String,
    row: Option<BotRowInfo>,
    at: Option<i64>,
}

/// A kind's records, and the newest one its page keeps apart from them.
type Records = (Vec<Record>, Option<(String, i64)>);

/// The one kind a question asks about, any kind of the registry.
fn any_kind_of(question: &str) -> Option<Kind> {
    match kinds::asked(&super::check::words(question)).as_slice() {
        [kind] => Some(*kind),
        _ => None,
    }
}

/// J22's follow-up (the coordinator's read: which and when answered with
/// a list): a kind's records with their last change, from its own
/// records: sessions, tasks, pools and accounts by their rows (a pool's
/// newest task), a project by its newest session, the rest from the
/// count's read of its page (`World::listed`: a move's time, a watch's
/// last change, an App's newest session). `None` when the kind wasn't
/// read.
fn records(world: &World, kind: Kind) -> Option<Records> {
    if let Some(rows) = rows_of(world, kind) {
        let out = rows
            .iter()
            .filter(|r| !r.name_hidden && !r.title.trim().is_empty())
            .map(|r| Record {
                name: r.title.clone(),
                row: Some(r.clone()),
                at: last_change(r, world),
            })
            .collect();
        return Some((out, None));
    }
    if kind == Kind::Project {
        let out = world
            .projects
            .iter()
            .filter(|p| !p.name.trim().is_empty())
            .map(|p| Record {
                name: p.name.clone(),
                row: Some(super::world::empty_row(
                    BotRowKind::Project,
                    p.id.clone(),
                    p.name.clone(),
                )),
                at: world
                    .sessions
                    .iter()
                    .filter(|s| s.project_id.as_deref() == Some(p.id.as_str()))
                    .filter_map(|s| s.at_ms)
                    .max(),
            })
            .collect();
        return Some((out, None));
    }
    let listed = world
        .listed
        .as_ref()
        .filter(|l| l.of == super::count::Of::of_kind(kind))?;
    // A kind counted without names (watches, reminders) is still known
    // by its newest.
    let names: Vec<String> = if listed.names.is_empty() {
        listed.newest.iter().map(|(n, _)| n.clone()).collect()
    } else {
        listed.names.clone()
    };
    let out = names
        .iter()
        .map(|name| Record {
            name: name.clone(),
            row: listed.rows.iter().find(|r| &r.title == name).cloned(),
            at: listed
                .newest
                .as_ref()
                .filter(|(n, _)| n == name)
                .map(|(_, at)| *at),
        })
        .collect();
    Some((out, listed.newest.clone()))
}

/// Whether a question asks which record of a kind changed last ("Which
/// move changed most recently?") or when ("When did my last move
/// change?").
fn newest_shape(question: &str) -> bool {
    let lower = question.trim().to_lowercase();
    let recent = ["recently", "last", "latest", "newest"]
        .iter()
        .any(|w| lower.contains(w));
    ((lower.starts_with("which") && lower.contains("changed"))
        || (lower.starts_with("when") && lower.contains("change")))
        && recent
}

/// The kind a which, when or find question needs read from its page
/// (`World::listed`): one the world's rows don't hold.
#[must_use]
pub fn listed_asked(question: &str) -> Option<super::count::Of> {
    if !(newest_shape(question) || name_asked(question).is_some()) {
        return None;
    }
    let kind = any_kind_of(question)?;
    let held = matches!(
        kind,
        Kind::Session | Kind::Task | Kind::Pool | Kind::Account | Kind::Project
    );
    (!held).then(|| super::count::Of::of_kind(kind))
}

/// "Which move changed most recently?", "When did my last move change?":
/// the kind's newest change, said as a time; plainly that AI Juggler
/// doesn't keep it where the kind keeps no time (never the list as if it
/// answered).
#[must_use]
pub fn when_last(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    if !newest_shape(question) || lang != BotLang::En {
        return None;
    }
    let kind = any_kind_of(question)?;
    let (records, newest_listed) = records(world, kind)?;
    let many = noun(kind, true);
    if records.is_empty() {
        // Counted without names and no newest kept: how many, plainly.
        let total = world
            .listed
            .as_ref()
            .filter(|l| l.of == super::count::Of::of_kind(kind))
            .map_or(0, |l| l.total);
        return Some(Direct {
            rows: Vec::new(),
            sentence: if total == 0 {
                format!("You have no {many}.")
            } else {
                format!("AI Juggler doesn't keep when your {many} last changed. You have {total}.")
            },
        });
    }
    let newest = records
        .iter()
        .filter_map(|r| r.at.map(|at| (at, r)))
        .max_by_key(|(at, _)| *at);
    if let Some((at, record)) = newest {
        return Some(Direct {
            rows: record.row.clone().into_iter().collect(),
            sentence: format!(
                "\u{201c}{}\u{201d} changed last, at {}.",
                record.name,
                time_words(at, world.now_ms)
            ),
        });
    }
    // A kind whose newest is kept apart from its names (a move named by
    // its way, its time kept with the newest).
    if let Some((name, at)) = newest_listed {
        return Some(Direct {
            rows: Vec::new(),
            sentence: format!(
                "\u{201c}{name}\u{201d} changed last, at {}.",
                time_words(at, world.now_ms)
            ),
        });
    }
    let shown: Vec<&Record> = records.iter().take(5).collect();
    let names = shown
        .iter()
        .map(|r| format!("\u{201c}{}\u{201d}", r.name))
        .collect::<Vec<_>>();
    let listed = match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    };
    Some(Direct {
        rows: shown.iter().filter_map(|r| r.row.clone()).collect(),
        sentence: format!(
            "AI Juggler doesn't keep when your {many} last changed. You have {}: {listed}.",
            records.len()
        ),
    })
}

/// The newest change of `rows` (a pool's is its newest task's).
fn newest<'w>(
    rows: impl Iterator<Item = &'w BotRowInfo>,
    world: &World,
) -> Option<(i64, &'w BotRowInfo)> {
    rows.filter(|r| !r.name_hidden && !r.title.trim().is_empty())
        .filter_map(|r| last_change(r, world).map(|at| (at, r)))
        .max_by_key(|(at, _)| *at)
}

/// "“X” changed last, at 7:44 PM today."
fn changed_at(at: i64, row: &BotRowInfo, world: &World) -> Direct {
    Direct {
        rows: vec![row.clone()],
        sentence: format!(
            "\u{201c}{}\u{201d} changed last, at {}.",
            row.title,
            time_words(at, world.now_ms)
        ),
    }
}

/// The name a find question gives: the words after "called" or "named".
fn name_asked(question: &str) -> Option<String> {
    let lower = question.to_lowercase();
    let at = ["called ", "named "]
        .iter()
        .find_map(|w| lower.find(w).map(|i| i + w.len()))?;
    let name: String = question[at..]
        .trim()
        .trim_end_matches(['.', '?', '!'])
        .trim_matches(['"', '\u{201c}', '\u{201d}', '\''])
        .trim()
        .to_owned();
    (!name.is_empty() && name.chars().count() <= 80).then_some(name)
}

/// "Find the task called web.": the kind's records with that name, or
/// plainly none.
#[must_use]
pub fn find_named(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    if lang != BotLang::En {
        return None;
    }
    let name = name_asked(question)?;
    // J22's follow-up ("Find the project called web." said none): every
    // kind of the registry, by its own records.
    let kind = any_kind_of(question)?;
    let (records, _) = records(world, kind)?;
    let wanted = name.to_lowercase();
    let found: Vec<&Record> = records
        .iter()
        .filter(|r| r.name.to_lowercase().contains(&wanted))
        .take(3)
        .collect();
    let sentence = match found.as_slice() {
        [] => format!("No {} is called \u{201c}{name}\u{201d}.", noun(kind, false)),
        [one] => found_one(one, kind, world),
        many => format!(
            "{} are the {} called \u{201c}{name}\u{201d}.",
            many.iter()
                .map(|r| format!("\u{201c}{}\u{201d}", r.name))
                .collect::<Vec<_>>()
                .join(" and "),
            noun(kind, true)
        ),
    };
    Some(Direct {
        rows: found.iter().filter_map(|r| r.row.clone()).collect(),
        sentence,
    })
}

/// J22's second read ("\"web\" is the project called \"web\"", said
/// back and nothing more): the one record found, with what its row holds:
/// a project's sessions and their states, a record's state, its project,
/// and when it last changed.
fn found_one(one: &Record, kind: Kind, world: &World) -> String {
    let noun = noun(kind, false);
    let mut said = Vec::new();
    if let Some(row) = &one.row {
        if kind == Kind::Project {
            let sessions: Vec<String> = world
                .sessions
                .iter()
                .filter(|s| s.project_id.as_deref() == Some(row.id.as_str()) && !s.name_hidden)
                .map(|s| match s.state {
                    Some(state) => format!(
                        "\u{201c}{}\u{201d} ({})",
                        s.title,
                        super::written::state_words(state)
                    ),
                    None => format!("\u{201c}{}\u{201d}", s.title),
                })
                .collect();
            said.push(match sessions.len() {
                0 => "no session in it".to_owned(),
                1 => format!("1 session in it, {}", sessions[0]),
                n => format!("{n} sessions in it, {}", sessions.join(" and ")),
            });
        } else if let Some(state) = row.state {
            said.push(super::written::state_words(state).to_owned());
        }
        if kind != Kind::Project
            && let Some(project) = row.project.as_deref().filter(|p| !p.trim().is_empty())
        {
            said.push(format!("in the project \u{201c}{project}\u{201d}"));
        }
    }
    if let Some(at) = one.at.or_else(|| one.row.as_ref().and_then(|r| r.at_ms)) {
        said.push(format!("last changed at {}", time_words(at, world.now_ms)));
    }
    if said.is_empty() {
        format!(
            "You have one {noun} called that: \u{201c}{}\u{201d}.",
            one.name
        )
    } else {
        format!(
            "The {noun} \u{201c}{}\u{201d}: {}.",
            one.name,
            said.join("; ")
        )
    }
}

/// A session's own name, its first words before the " · " the naming
/// rule adds ("web · started 10:20 PM" is "web").
fn short_name(row: &BotRowInfo) -> String {
    row.title
        .split(" \u{b7} ")
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase()
}

/// The session or task a question names by its own name, its project's
/// or its words (the first whole-word match; none when two differ).
fn named_record<'w>(question: &str, world: &'w World) -> Option<&'w BotRowInfo> {
    let said = super::check::words(question);
    let says = |name: &str| {
        let name = super::check::words(name);
        !name.is_empty() && said.windows(name.len()).any(|w| w == name.as_slice())
    };
    let mut hits = world
        .sessions
        .iter()
        .chain(&world.tasks)
        .filter(|r| !r.name_hidden)
        .filter(|r| says(&short_name(r)) || says(&r.title));
    let first = hits.next()?;
    hits.all(|r| std::ptr::eq(r, first) || r.title == first.title)
        .then_some(first)
}

/// The place a where-question asks ("what branch is web on": `branch`).
fn place_shape(question: &str) -> Option<&'static str> {
    let lower = question.trim().to_lowercase();
    if !(lower.starts_with("what ") || lower.starts_with("which ")) || lower.contains(" most ") {
        return None;
    }
    let said = super::check::words(&lower);
    let ends = said.last().is_some_and(|w| w == "on" || w == "in");
    match said.get(1).map(String::as_str) {
        Some("branch") => Some("branch"),
        Some("project") if ends => Some("project"),
        Some("pool") if ends => Some("pool"),
        _ => None,
    }
}

/// Whether an order question asks for the first (`Some(true)`) or the
/// last (`Some(false)`) started.
fn order_shape(question: &str) -> Option<bool> {
    let lower = question.trim().to_lowercase();
    // "the latest messages in the Team pool" asks for messages, not the
    // newest pool (J22's follow-up).
    if lower.starts_with("when") || lower.contains("message") || lower.contains("nachricht") {
        return None;
    }
    let said = super::check::words(&lower);
    let has = |w: &str| said.iter().any(|x| x == w);
    let first = has("first") || has("earliest") || has("oldest");
    let last = has("recently") || has("newest") || has("latest") || (has("started") && has("last"));
    (first != last && (has("started") || has("newest") || has("oldest") || has("latest")))
        .then_some(first)
}

fn changed_shape(question: &str) -> bool {
    let lower = question.trim().to_lowercase();
    lower.starts_with("what")
        && lower.contains("changed")
        && (lower.contains("recently") || lower.contains("last") || lower.contains("latest"))
        && kind_of(question).is_none()
}

fn most_shape(question: &str) -> bool {
    let lower = question.to_lowercase();
    lower.contains("pool") && lower.contains("most task")
}

fn contents_shape(question: &str) -> bool {
    let lower = question.trim().to_lowercase();
    (lower.starts_with("what's in") || lower.starts_with("what is in")) && lower.contains("pool")
}

/// Whether code answers `question` itself by its shape (the planned path
/// then reads nothing for it and never counts it; English only).
#[must_use]
pub fn shaped(question: &str) -> bool {
    newest_shape(question) && any_kind_of(question).is_some()
        || name_asked(question).is_some() && any_kind_of(question).is_some()
        || place_shape(question).is_some()
        || (order_shape(question).is_some() && kind_of(question).is_some())
        || changed_shape(question)
        || most_shape(question)
        || contents_shape(question)
}

/// 0.5.5 (the accuracy round): "what branch is web on", "which project is
/// api in", "which pool is “Sign the build” in": where a named session or
/// task is, from its row.
#[must_use]
pub fn place_of(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    if lang != BotLang::En {
        return None;
    }
    let (place, what): (&str, fn(&BotRowInfo) -> Option<&String>) = match place_shape(question)? {
        "branch" => ("on branch", |r| r.branch.as_ref()),
        "project" => ("in project", |r| r.project.as_ref()),
        _ => ("in pool", |r| r.pool.as_ref()),
    };
    let row = named_record(question, world)?;
    let sentence = match what(row) {
        Some(at) => format!(
            "\u{201c}{}\u{201d} is {place} \u{201c}{at}\u{201d}.",
            row.title
        ),
        None => format!(
            "AI Juggler records no {} for \u{201c}{}\u{201d}.",
            place.trim_start_matches("in ").trim_start_matches("on "),
            row.title
        ),
    };
    Some(Direct {
        rows: vec![row.clone()],
        sentence,
    })
}

/// 0.5.5: "which session started first", "… most recently", "the newest
/// session": the kind's first or last started (a session's start, a
/// task's or pool's last change), said with its time.
#[must_use]
pub fn started_order(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    if lang != BotLang::En {
        return None;
    }
    let first = order_shape(question)?;
    let kind = kind_of(question)?;
    let rows = rows_of(world, kind)?;
    let at = |r: &BotRowInfo| r.started_ms.or_else(|| last_change(r, world));
    let timed = rows
        .iter()
        .filter(|r| !r.name_hidden)
        .filter_map(|r| at(r).map(|t| (t, r)));
    let pick = if first {
        timed.min_by_key(|(t, _)| *t)
    } else {
        timed.max_by_key(|(t, _)| *t)
    };
    let Some((t, row)) = pick else {
        return Some(Direct {
            rows: Vec::new(),
            sentence: format!("You have no {}.", noun(kind, true)),
        });
    };
    let verb = if kind == Kind::Session {
        "started"
    } else {
        "changed"
    };
    Some(Direct {
        rows: vec![row.clone()],
        sentence: format!(
            "\u{201c}{}\u{201d} {verb} {}, at {}.",
            row.title,
            if first { "first" } else { "last" },
            time_words(t, world.now_ms)
        ),
    })
}

/// 0.5.5: "what changed most recently", "what changed last": the newest
/// change of any session, task or pool, with its time.
#[must_use]
pub fn changed_last(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    if lang != BotLang::En || !changed_shape(question) {
        return None;
    }
    let all = world
        .sessions
        .iter()
        .chain(&world.tasks)
        .chain(&world.pools);
    Some(match newest(all, world) {
        None => Direct {
            rows: Vec::new(),
            sentence: "Nothing has a change AI Juggler records.".to_owned(),
        },
        Some((at, row)) => changed_at(at, row, world),
    })
}

/// A pool's tasks.
fn tasks_of<'w>(pool: &BotRowInfo, world: &'w World) -> Vec<&'w BotRowInfo> {
    world
        .tasks
        .iter()
        .filter(|t| t.pool_id.as_deref() == Some(pool.id.as_str()) && !t.name_hidden)
        .collect()
}

fn listed_names(rows: &[&BotRowInfo]) -> String {
    let names: Vec<String> = rows
        .iter()
        .map(|r| format!("\u{201c}{}\u{201d}", r.title))
        .collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// 0.5.5: "which pool has the most tasks": counted by code from the
/// tasks' pools.
#[must_use]
pub fn most_tasks(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    if lang != BotLang::En || !most_shape(question) {
        return None;
    }
    let best = world
        .pools
        .iter()
        .filter(|p| !p.name_hidden)
        .map(|p| (tasks_of(p, world).len(), p))
        .max_by_key(|(n, _)| *n);
    Some(match best {
        Some((n, pool)) if n > 0 => Direct {
            rows: vec![pool.clone()],
            sentence: format!("\u{201c}{}\u{201d} has the most tasks: {n}.", pool.title),
        },
        _ => Direct {
            rows: Vec::new(),
            sentence: "None of your pools has a task.".to_owned(),
        },
    })
}

/// 0.5.5: "what's in the Release pool": the named pool's tasks, every one.
#[must_use]
pub fn pool_contents(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    if lang != BotLang::En || !contents_shape(question) {
        return None;
    }
    let said = super::check::words(&question.to_lowercase());
    let pool = world.pools.iter().filter(|p| !p.name_hidden).find(|p| {
        let name = super::check::words(&p.title);
        !name.is_empty() && said.windows(name.len()).any(|w| w == name.as_slice())
    })?;
    let tasks = tasks_of(pool, world);
    let sentence = if tasks.is_empty() {
        format!("\u{201c}{}\u{201d} holds no task.", pool.title)
    } else {
        format!(
            "\u{201c}{}\u{201d} holds {} {}: {}.",
            pool.title,
            tasks.len(),
            if tasks.len() == 1 { "task" } else { "tasks" },
            listed_names(&tasks)
        )
    };
    let mut rows = vec![pool.clone()];
    rows.extend(tasks.into_iter().cloned());
    Some(Direct { rows, sentence })
}

/// Every direct answer, in order: the first that reads the question.
#[must_use]
pub fn any(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    when_last(question, world, lang)
        .or_else(|| find_named(question, world, lang))
        .or_else(|| place_of(question, world, lang))
        .or_else(|| started_order(question, world, lang))
        .or_else(|| changed_last(question, world, lang))
        .or_else(|| most_tasks(question, world, lang))
        .or_else(|| pool_contents(question, world, lang))
}

/// Words a reply may join code's sentence with.
const JOINING: [&str; 14] = [
    "the", "a", "your", "you", "it", "was", "is", "at", "of", "in", "called", "named", "on", "has",
];

/// The reply says code's sentence: every quoted name and time in it is
/// code's, and nothing quoted or numbered beyond them.
#[must_use]
pub fn says(text: &str, direct: &Direct) -> bool {
    let quoted = |s: &str| -> Vec<String> {
        s.split(['\u{201c}', '\u{201d}', '"'])
            .skip(1)
            .step_by(2)
            .map(|q| q.trim().to_lowercase())
            .filter(|q| !q.is_empty())
            .collect()
    };
    let own = quoted(&direct.sentence);
    let said = quoted(text);
    let numbers = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let own_numbers = numbers(&direct.sentence);
    // Its words are code's sentence's, give or take a few joining ones
    // (the gate's run echoed the note: "AI Juggler found this by code…").
    let own_words = super::check::words(&direct.sentence);
    let only_code_words = super::check::words(text).iter().all(|w| {
        own_words.contains(w)
            || JOINING.contains(&w.as_str())
            || kinds::of_word(w).is_some()
            || w.chars().all(|c| c.is_ascii_digit())
    });
    only_code_words
        && own.iter().all(|q| said.contains(q))
        && said.iter().all(|q| own.contains(q))
        && numbers(text).iter().all(|n| own_numbers.contains(n))
        && numbers(text).len() >= own_numbers.len().min(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::bot::world::empty_row;

    fn world() -> World {
        let task = |id: &str, title: &str, at: i64, pool: &str| BotRowInfo {
            at_ms: Some(at),
            pool_id: Some(pool.to_owned()),
            ..empty_row(BotRowKind::Task, id.to_owned(), title.to_owned())
        };
        World {
            now_ms: 1_000_000_000_000,
            tasks: vec![
                task("t1", "Sign the build", 1_000_000_000_000 - 3_600_000, "p1"),
                task("t2", "Write notes", 1_000_000_000_000 - 7_200_000, "p1"),
            ],
            pools: vec![BotRowInfo {
                at_ms: Some(1),
                ..empty_row(BotRowKind::Pool, "p1".to_owned(), "Release".to_owned())
            }],
            ..World::default()
        }
    }

    /// The when-question: the newest change, as a time; a pool's is its
    /// newest task's.
    #[test]
    fn the_last_change_is_said_as_a_time() {
        let w = world();
        let task = when_last("When did my last task change?", &w, BotLang::En).unwrap();
        assert!(
            task.sentence
                .starts_with("\u{201c}Sign the build\u{201d} changed last, at "),
            "{}",
            task.sentence
        );
        assert!(
            task.sentence.contains(" today") || task.sentence.contains(" yesterday"),
            "{}",
            task.sentence
        );
        let pool = when_last("When did my last pool change?", &w, BotLang::En).unwrap();
        assert!(
            pool.sentence
                .starts_with("\u{201c}Release\u{201d} changed last")
        );
        assert!(says(&pool.sentence, &pool));
        assert!(
            !says("\u{201c}Release\u{201d} changed last.", &pool),
            "the time is code's"
        );
        let echoed = format!(
            "AI Juggler found this by code, in the records: {}",
            pool.sentence
        );
        assert!(!says(&echoed, &pool), "the note isn't the answer");
        let plain = pool.sentence.replace(
            "\u{201c}Release\u{201d}",
            "The pool \u{201c}Release\u{201d}",
        );
        assert!(says(&plain, &pool), "a kind's own word may join it");
    }

    /// Find by name: the match named, or plainly none.
    #[test]
    fn find_names_the_match_or_says_none() {
        let w = world();
        let none = find_named("Find the task called web.", &w, BotLang::En).unwrap();
        assert_eq!(none.sentence, "No task is called \u{201c}web\u{201d}.");
        assert!(says("No task is called \u{201c}web\u{201d}.", &none));
        assert!(!says(
            "\u{201c}Sign the build\u{201d} is called web.",
            &none
        ));
        let one = find_named("Find the pool called release.", &w, BotLang::En).unwrap();
        // J22's second read: what the row holds, never the name said back.
        assert!(
            one.sentence
                .starts_with("The pool \u{201c}Release\u{201d}: last changed at "),
            "{}",
            one.sentence
        );
    }

    /// 0.5.5's round: the questions code now answers itself, each from the
    /// records, and only those by their shape.
    #[test]
    fn the_rounds_misses_are_answered_by_code() {
        let now = 1_000_000_000_000;
        let session =
            |id: &str, title: &str, started: i64, project: &str, branch: Option<&str>| BotRowInfo {
                started_ms: Some(started),
                at_ms: Some(started),
                project: Some(project.to_owned()),
                branch: branch.map(str::to_owned),
                ..empty_row(BotRowKind::Session, id.to_owned(), title.to_owned())
            };
        let mut w = world();
        w.sessions = vec![
            session(
                "s-web",
                "web \u{b7} started 10:20 PM",
                now - 20 * 60_000,
                "web",
                Some("main"),
            ),
            session(
                "s-api",
                "api \u{b7} started 10:28 PM",
                now - 12 * 60_000,
                "api",
                None,
            ),
        ];
        w.pools.push(empty_row(
            BotRowKind::Pool,
            "p2".to_owned(),
            "Team".to_owned(),
        ));
        let said = |d: Option<Direct>| d.map(|d| d.sentence).unwrap_or_default();
        assert_eq!(
            said(place_of("what branch is web on", &w, BotLang::En)),
            "\u{201c}web \u{b7} started 10:20 PM\u{201d} is on branch \u{201c}main\u{201d}."
        );
        assert_eq!(
            said(place_of("which project is api in?", &w, BotLang::En)),
            "\u{201c}api \u{b7} started 10:28 PM\u{201d} is in project \u{201c}api\u{201d}."
        );
        assert!(
            said(started_order(
                "which session started first",
                &w,
                BotLang::En
            ))
            .starts_with("\u{201c}web")
        );
        assert!(
            said(started_order(
                "which session started most recently",
                &w,
                BotLang::En
            ))
            .starts_with("\u{201c}api")
        );
        assert!(
            said(changed_last("what changed most recently", &w, BotLang::En))
                .contains("changed last, at ")
        );
        assert_eq!(
            said(most_tasks("which pool has the most tasks", &w, BotLang::En)),
            "\u{201c}Release\u{201d} has the most tasks: 2."
        );
        assert_eq!(
            said(pool_contents("what's in the Release pool", &w, BotLang::En)),
            "\u{201c}Release\u{201d} holds 2 tasks: \u{201c}Sign the build\u{201d} and \u{201c}Write notes\u{201d}."
        );
        for q in [
            "what branch is web on",
            "which project is api in?",
            "which session started first",
            "what changed most recently",
            "which pool has the most tasks",
            "what's in the Release pool",
        ] {
            assert!(shaped(q), "{q}");
        }
        for q in [
            "what are my sessions",
            "which project has the most sessions",
            "how many projects do I have",
        ] {
            assert!(!shaped(q), "{q}");
        }
        let d = place_of("what branch is web on", &w, BotLang::En).unwrap();
        assert!(says(&d.sentence, &d));
    }
}
