//! The live resolvers (ADR-0038 §5 step 4, ADR-0037 §3): a node a walk
//! picked becomes one plain line, read **now** from the module that owns
//! what it points at. An entity node holds no state, so what a session is
//! doing, an Account's room or a task's state is never a remembered one.
//! A memory node's line is the record's own words, said as the user's
//! ("You said …", "You call … …") with its age composed by code. A turn's
//! line is the ledger's (ADR-0037 §5.4): the question in the user's words
//! and when, never the answer shown then. Agent-written names come from
//! the records already through the guard; a line whose source is gone is
//! no line ("no longer here" is never invented).

use std::fmt::Write as _;

use juggler_core::storage::Storage;
use juggler_core::storage::memory::Kind;
use juggler_core::storage::memory::world::entity_matches;

use crate::features::bot::dto::{BotRowInfo, BotRowKind};
use crate::features::bot::world::World;
use crate::features::bot::written::{neutral, state_words};

/// What a node is, in the user's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plain {
    /// A session.
    Session,
    /// A project.
    Project,
    /// An App or profile.
    App,
    /// An Account.
    Account,
    /// A pool.
    Pool,
    /// A task.
    Task,
    /// Something the user said or set.
    Memory,
    /// An earlier question.
    Earlier,
    /// A fact, rule or question node's own label.
    Note,
}

impl Plain {
    /// The word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Project => "project",
            Self::App => "App",
            Self::Account => "Account",
            Self::Pool => "pool",
            Self::Task => "task",
            Self::Memory => "memory",
            Self::Earlier => "earlier question",
            Self::Note => "note",
        }
    }
}

/// A node as one line, read now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// What it is.
    pub plain: Plain,
    /// Its short name (for "connected to …").
    pub name: String,
    /// The line for the model's context.
    pub line: String,
    /// For a memory: the record's kind and subject key (the breakdown
    /// counts by kind, once per subject).
    pub record: Option<(Kind, String)>,
    /// For an earlier question: its topic (another topic's stays there).
    pub topic: Option<String>,
}

/// "2 days ago", composed by code (ADR-0037 §3).
#[must_use]
pub fn age_words(now_ms: i64, then_ms: i64) -> String {
    let minutes = now_ms.saturating_sub(then_ms).max(0) / 60_000;
    match minutes {
        0 => "just now".to_owned(),
        1 => "a minute ago".to_owned(),
        m if m < 60 => format!("{m} minutes ago"),
        m if m < 120 => "an hour ago".to_owned(),
        m if m < 60 * 24 => format!("{} hours ago", m / 60),
        m if m < 60 * 48 => "yesterday".to_owned(),
        m => format!("{} days ago", m / (60 * 24)),
    }
}

/// The first 20 words, in curly quotes, neutralised (a record's words as
/// data).
#[must_use]
pub fn quoted(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().take(20).collect();
    format!("\u{201c}{}\u{201d}", neutral(&words.join(" ")))
}

/// [`row_line`], for tests elsewhere.
#[cfg(test)]
#[must_use]
pub fn row_line_for_tests(row: &BotRowInfo) -> String {
    row_line(row)
}

fn row_line(row: &BotRowInfo) -> String {
    let kind = match row.kind {
        BotRowKind::Session => "session",
        BotRowKind::Task => "task",
        BotRowKind::Account => "Account",
        BotRowKind::Memory => "memory",
        BotRowKind::FeedItem => "feed post",
        BotRowKind::Pool => "pool",
        BotRowKind::App => "App",
        BotRowKind::Project => "project",
    };
    let mut line = format!("{kind} {}", quoted(&row.title));
    if let Some(state) = row.state {
        let _ = write!(line, ", {} now", state_words(state));
    }
    if let Some(project) = &row.project {
        let _ = write!(line, ", in project {}", quoted(project));
    }
    if let Some(app) = &row.app_label {
        let _ = write!(line, ", in {}", quoted(app));
    }
    if let Some(pool) = &row.pool {
        let _ = write!(line, ", pool {}", quoted(pool));
    }
    if let Some(used) = row.used_percent {
        let window = match row.window.as_deref() {
            Some("five_hour") => " of its five-hour window",
            Some("weekly") => " of its weekly window",
            _ => "",
        };
        // 0.5.7 (class D): room said as what is left ("4% left … (96%
        // used)"), never only the share used.
        let left = 100_u32.saturating_sub(used);
        // D-181: a figure from an old reading never reads as now.
        match row.used_note.as_deref() {
            Some(note) if note.starts_with("estimated") => {
                let _ = write!(
                    line,
                    ", about {left}% left{window} now ({used}% used, {note})"
                );
            }
            Some(note) => {
                let _ = write!(line, ", {left}% left{window} ({used}% used) {note}");
            }
            None => {
                let _ = write!(line, ", {left}% left{window} now ({used}% used)");
            }
        }
    }
    // AJ-E3875: an Account signed in through several apps or profiles
    // says which ("signed in through “Work Max” and “Claude app”").
    if let [rest @ .., last] = row.folder_names.as_slice()
        && !rest.is_empty()
    {
        let rest: Vec<String> = rest.iter().map(|n| quoted(n)).collect();
        let _ = write!(
            line,
            ", signed in through {} and {}",
            rest.join(", "),
            quoted(last)
        );
    }
    // 0.5.7 (must 7): an Account that can't run for its sign-in.
    if let Some(sign_in) = &row.sign_in {
        let _ = write!(line, ", {sign_in}");
    }
    line
}

fn named(plain: Plain, name: &str, line: String) -> Resolved {
    Resolved {
        plain,
        name: name.to_owned(),
        line,
        record: None,
        topic: None,
    }
}

/// The node with this key as one line, read now; `None` when what it
/// points at is gone (or is only structure, like a topic).
///
/// 0.5.7: an entity is found by [`entity_matches`], the one encoding's
/// read-back, so a key that holds a hashed id (a Claude Desktop app's
/// folder, with its space) resolves like any other.
#[must_use]
pub fn resolve(
    storage: &Storage,
    world: &World,
    key: &str,
    label: Option<&str>,
) -> Option<Resolved> {
    let (kind, id) = key.split_once(':')?;
    let is = |k: &str, candidate: &str| entity_matches(k, candidate, key);
    match kind {
        "session" => find(&world.sessions, "session", key)
            .map(|r| named(Plain::Session, &r.title, row_line(r))),
        "task" => {
            find(&world.tasks, "task", key).map(|r| named(Plain::Task, &r.title, row_line(r)))
        }
        "account" => find(&world.accounts, "account", key)
            .map(|r| named(Plain::Account, &r.title, row_line(r))),
        "project" => {
            let id = world
                .projects
                .iter()
                .map(|p| p.id.as_str())
                .chain(
                    world
                        .sessions
                        .iter()
                        .filter_map(|r| r.project_id.as_deref()),
                )
                .chain(world.tasks.iter().filter_map(|r| r.project_id.as_deref()))
                .find(|p| is("project", p))?;
            let name = world.project_name(id).or_else(|| {
                world
                    .projects
                    .iter()
                    .find(|p| p.id == id)
                    .map(|p| p.name.clone())
            })?;
            let running = world
                .sessions
                .iter()
                .filter(|r| r.project_id.as_deref() == Some(id))
                .filter(|r| r.state == Some(crate::features::bot::dto::BotState::Working))
                .count();
            Some(named(
                Plain::Project,
                &name,
                format!(
                    "project {}, {running} of its sessions working now",
                    quoted(&name)
                ),
            ))
        }
        "app" => world
            .sessions
            .iter()
            .find(|r| r.app_id.as_deref().is_some_and(|a| is("app", a)))
            .and_then(|r| r.app_label.clone())
            .map(|name| named(Plain::App, &name, format!("App {}", quoted(&name)))),
        "pool" => {
            let id = world
                .pools
                .iter()
                .map(|p| p.id.as_str())
                .chain(world.tasks.iter().filter_map(|r| r.pool_id.as_deref()))
                .find(|p| is("pool", p))?;
            world
                .pool_name(id)
                .or_else(|| {
                    world
                        .pools
                        .iter()
                        .find(|p| p.id == id)
                        .map(|p| p.title.clone())
                })
                .map(|name| named(Plain::Pool, &name, format!("pool {}", quoted(&name))))
        }
        "memory" => memory_line(storage, world, id),
        "turn" => {
            let turn = storage.chat().turn(id).ok().flatten()?;
            // A forgotten turn, or one whose answer the user marked wrong
            // (AJ-E1548 #2: never sent back), is no line.
            let flagged = serde_json::from_str::<serde_json::Value>(&turn.entities)
                .ok()
                .and_then(|meta| meta.get("flagged").and_then(serde_json::Value::as_bool))
                .unwrap_or(false);
            if turn.redacted || flagged || turn.question.trim().is_empty() {
                return None;
            }
            Some(Resolved {
                plain: Plain::Earlier,
                name: quoted(&turn.question),
                line: format!(
                    "earlier you asked {} ({})",
                    quoted(&turn.question),
                    age_words(world.now_ms, turn.at_ms)
                ),
                record: None,
                topic: Some(turn.topic),
            })
        }
        "preference" | "behaviour" | "rule" => match observed(storage, id) {
            Some(record) => observed_line(storage, world, kind, &record),
            None if kind == "rule" => note(label),
            None => None,
        },
        "fact" | "question" => note(label),
        _ => None,
    }
}

/// The row of `kind` whose node key is `key`.
/// The record a node key names, when it is one Bot cites with a handle (a
/// session, task, Account or pool).
#[must_use]
pub fn row_of<'a>(world: &'a World, key: &str) -> Option<&'a BotRowInfo> {
    let (kind, _) = key.split_once(':')?;
    match kind {
        "session" => find(&world.sessions, kind, key),
        "task" => find(&world.tasks, kind, key),
        "account" => find(&world.accounts, kind, key),
        "pool" => find(&world.pools, kind, key),
        _ => None,
    }
}

fn find<'a>(rows: &'a [BotRowInfo], kind: &str, key: &str) -> Option<&'a BotRowInfo> {
    rows.iter().find(|r| entity_matches(kind, &r.id, key))
}

/// A fact, rule or question node's own label as a note.
fn note(label: Option<&str>) -> Option<Resolved> {
    label
        .filter(|l| !l.trim().is_empty())
        .map(|l| named(Plain::Note, l, format!("note {}", quoted(l))))
}

/// 0.5.7: what was learned with an observed record (ADR-0042 §7.2): its
/// preference or rule says the record's words, its behaviour what the
/// user did, both read now; flagged as observed (`record`), so an engine
/// off the Mac, or learning switched off, never gets them.
fn observed_line(
    storage: &Storage,
    world: &World,
    kind: &str,
    record: &juggler_core::storage::memory::Record,
) -> Option<Resolved> {
    let mut line = memory_line(storage, world, &record.subject_id)?;
    if kind == "behaviour" {
        let why = record
            .payload
            .get("why")
            .and_then(serde_json::Value::as_str)?;
        line.line = format!(
            "what you do: {} ({})",
            neutral(why),
            age_words(world.now_ms, record.as_of_ms)
        );
    }
    Some(line)
}

/// The current `observed` record of subject id `subject_id`, if any.
fn observed(storage: &Storage, subject_id: &str) -> Option<juggler_core::storage::memory::Record> {
    storage
        .memory()
        .current_by_subject(subject_id)
        .ok()
        .flatten()
        .filter(|r| r.kind == Kind::Observed && !r.untrusted)
}

fn memory_line(storage: &Storage, world: &World, subject_id: &str) -> Option<Resolved> {
    let now_ms = world.now_ms;
    let record = storage
        .memory()
        .current_by_subject(subject_id)
        .ok()
        .flatten()?;
    if record.untrusted {
        return None;
    }
    let age = age_words(now_ms, record.as_of_ms);
    let about = record
        .payload
        .get("about")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let line = match record.kind {
        Kind::Preference if record.subject_key.starts_with("alias:") => format!(
            "you call {} {} (you said, {age})",
            quoted(about.as_deref().unwrap_or("it")),
            quoted(&record.text)
        ),
        Kind::Preference => format!(
            "what matters most to you: {} (you said, {age})",
            quoted(&record.text)
        ),
        Kind::Note => format!("you said: {} ({age})", quoted(&record.text)),
        Kind::Asked => format!("you asked {} ({age})", quoted(&record.text)),
        Kind::StandingRequest => format!("you asked to be told: {} ({age})", quoted(&record.text)),
        // 0.5.6 (the coordinator's proof): what Bot noticed from what the
        // user does, its project by name (the record keeps ids only). Only
        // an on-device engine is given it (`assemble`, §7.5).
        Kind::Observed => {
            let derived: crate::features::learning::derive::Derived =
                serde_json::from_value(record.payload.clone()).ok()?;
            let name = (derived.subject_kind == "project")
                .then(|| {
                    world.project_name(&derived.subject_id).or_else(|| {
                        world
                            .projects
                            .iter()
                            .find(|p| p.id == derived.subject_id)
                            .map(|p| p.name.clone())
                    })
                })
                .flatten()
                .unwrap_or_else(|| derived.subject_id.clone());
            format!(
                "noticed from what you do: {} ({age})",
                quoted(&crate::features::learning::derive::label(&derived, &name))
            )
        }
        _ => return None,
    };
    Some(Resolved {
        plain: Plain::Memory,
        name: quoted(&record.text),
        line,
        record: Some((record.kind, record.subject_key.clone())),
        topic: None,
    })
}
