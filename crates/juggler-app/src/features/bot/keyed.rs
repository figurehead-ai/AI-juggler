//! Bot v3 §3.6 (0.5.11, item 7): **a request line with the world-model
//! nodes it names.** The builder that writes a line (the `<user>`
//! block's, Bot's memory topic's) puts the node keys of what the line
//! names on it, so the last resort links those records without reading
//! the line again: the handle is the node's own key, never a name matched
//! back to a record. A line that names nothing carries none, and the
//! request says the text only, as before.
//!
//! [`rows`] turns node keys into linked rows, by the key's own kind: a
//! memory the What Bot remembers screen lists opens there, on its key
//! (where it can be corrected or forgotten); a session, task, Account or
//! pool is its record's row; a project its page.

use crate::features::ai::world::pack::{self, Sort};
use crate::features::bot::dto::{BotRowInfo, BotRowKind};
use crate::features::bot::world::{World, empty_row};

/// One line of the request and the nodes it names, in its order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keyed {
    /// The line, as the request says it.
    pub text: String,
    /// The world-model keys of the records it names, in its order.
    pub nodes: Vec<String>,
}

impl Keyed {
    /// `text` naming the nodes `nodes`.
    #[must_use]
    pub fn new(text: impl Into<String>, nodes: Vec<String>) -> Self {
        Self {
            text: text.into(),
            nodes,
        }
    }
}

impl From<String> for Keyed {
    fn from(text: String) -> Self {
        Self::new(text, Vec::new())
    }
}

impl From<&str> for Keyed {
    fn from(text: &str) -> Self {
        Self::new(text, Vec::new())
    }
}

/// The lines' texts, in order (what the request says).
#[must_use]
pub fn texts(lines: &[Keyed]) -> Vec<String> {
    lines.iter().map(|line| line.text.clone()).collect()
}

/// Whether `key` is a record's node (a session, a project, an Account,
/// …), not a memory about one.
#[must_use]
pub fn of_a_record(key: &str) -> bool {
    pack::kind_of_key(key).is_some_and(|kind| kind.sort == Sort::Entity)
}

/// The linked rows `nodes` name, in their order; a node that names
/// nothing now (forgotten, gone, a kind with no row) has none.
#[must_use]
pub fn rows(
    storage: &juggler_core::storage::Storage,
    world: &World,
    nodes: &[String],
    now_ms: i64,
) -> Vec<BotRowInfo> {
    nodes
        .iter()
        .filter_map(|key| row(storage, world, key, now_ms))
        .collect()
}

fn row(
    storage: &juggler_core::storage::Storage,
    world: &World,
    key: &str,
    now_ms: i64,
) -> Option<BotRowInfo> {
    let kind = pack::kind_of_key(key)?;
    if kind.sort == Sort::Entity {
        return crate::features::ai::world::resolve::row_of(world, key)
            .cloned()
            .or_else(|| project_row(world, key));
    }
    if !kind.sort.listed() {
        return None;
    }
    memory_row(storage, key, now_ms)
}

/// A memory the What Bot remembers screen lists, as a row that opens it
/// there: its own sentence (a Pattern's names the act and its count),
/// with why Bot noticed it when it was learned from what the user does.
fn memory_row(
    storage: &juggler_core::storage::Storage,
    key: &str,
    now_ms: i64,
) -> Option<BotRowInfo> {
    let item = crate::features::bot::memory_screen::item(storage, key, now_ms).ok()??;
    let text = item.text.trim().trim_end_matches('.').to_owned();
    let title = match item.why.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
        Some(why) => format!("{text} \u{b7} {}", why.trim_end_matches('.')),
        None => text,
    };
    Some(BotRowInfo {
        memory_key: Some(item.key.clone()),
        noticed: !item.permanent,
        ..empty_row(BotRowKind::Memory, item.key, title)
    })
}

/// A project's node as its page's row: its id and name from a session or
/// task in it, the newest activity there as its time.
fn project_row(world: &World, key: &str) -> Option<BotRowInfo> {
    let kind = pack::entity_of_row(BotRowKind::Project.wire())?;
    let in_it: Vec<&BotRowInfo> = world
        .sessions
        .iter()
        .chain(&world.tasks)
        .filter(|row| {
            row.project_id
                .as_deref()
                .and_then(|id| pack::entity_key(kind.name, id))
                .is_some_and(|k| k == key)
        })
        .collect();
    let first = in_it.first()?;
    let id = first.project_id.clone()?;
    let name = in_it.iter().find_map(|row| row.project.clone())?;
    Some(BotRowInfo {
        at_ms: in_it.iter().filter_map(|row| row.at_ms).max(),
        ..empty_row(BotRowKind::Project, id, name)
    })
}
