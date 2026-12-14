//! 0.5.7 (D-TBD, the coordinator's ruling on follow-ups): **what the
//! conversation carries into every question's smart context**, built by
//! code from the topic's kept turns and the records now.
//!
//! - **Recent exchanges** (ADR-0037 §5.3's `recent turns`, never built
//!   for the loop before): the last [`RECENT`] questions with what Bot
//!   said then, so "how long", "do it" and "why?" have their thread.
//!   Older turns stay in the ledger ([`super::ledger`]), question only.
//! - **Talked about**: the records the last answers cited or named,
//!   newest turn first and, within a turn, in the order the answer named
//!   them ("first one" is the first one said). Each is read again from
//!   the records now (live over stored, ADR-0037 §3), so a state said
//!   then never passes as now.
//! - **The others of its kind**: when a record talked about is of a kind
//!   with only a few records (Accounts, usually), the rest of that kind;
//!   of a large kind (Sessions), the few open or needing the user. So
//!   "the other one" and "no, the business one" have their candidates in
//!   view (north star §1 step 3, expand by the kind).
//!
//! This is retrieval: it decides what the model sees, never the answer.

use juggler_core::storage::memory::Turn;

use super::dto::{BotRowInfo, BotRowKind};
use super::history::Meta;
use super::world::World;

/// How many of the newest turns go in with their answers.
pub const RECENT: usize = 3;
/// The most records talked about.
pub const TALKED_MAX: usize = 6;
/// The most other records of a small kind.
pub const OTHERS_MAX: usize = 4;
/// A kind with at most this many records lists the others.
const FEW: usize = 5;
/// The most words kept of an earlier answer.
const ANSWER_WORDS: usize = 45;
/// The most words kept of an earlier question.
const QUESTION_WORDS: usize = 20;

/// What the conversation carries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thread {
    /// The last exchanges, oldest first: the question and what Bot said.
    pub recent: Vec<(String, String)>,
    /// The records talked about, newest first, as they are now.
    pub talked: Vec<BotRowInfo>,
    /// The other records of a small kind talked about, as they are now.
    pub others: Vec<BotRowInfo>,
}

/// The thread of `turns` (the topic's kept turns, newest first) against
/// the records now.
#[must_use]
pub fn thread(turns: &[Turn], world: Option<&World>) -> Thread {
    let kept: Vec<&Turn> = turns.iter().filter(|t| !t.redacted).collect();
    let recent = kept
        .iter()
        .take(RECENT)
        .rev()
        .map(|t| {
            (
                cut_words(&t.question, QUESTION_WORDS),
                cut_words(t.shown.as_deref().unwrap_or_default(), ANSWER_WORDS),
            )
        })
        .collect();
    let mut talked: Vec<BotRowInfo> = Vec::new();
    for turn in &kept {
        for row in named_in(turn, world) {
            if talked.len() >= TALKED_MAX {
                break;
            }
            if !talked.iter().any(|t| t.kind == row.kind && t.id == row.id) {
                talked.push(row);
            }
        }
    }
    let others = world.map_or_else(Vec::new, |w| others_of(&talked, w));
    Thread {
        recent,
        talked,
        others,
    }
}

/// `text`'s first `max` words on one line ("…" when cut).
fn cut_words(text: &str, max: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out = words
        .iter()
        .take(max)
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    if words.len() > max {
        out.push('\u{2026}');
    }
    out
}

/// A record's name without the detail its title carries after " · "
/// ("api · started 10:21 PM").
fn base_name(title: &str) -> &str {
    title.split(" \u{b7} ").next().unwrap_or(title).trim()
}

/// Every record a question may name, by kind (memories are the memory
/// tools' own; projects and Apps aren't rows).
fn records(world: &World) -> impl Iterator<Item = &BotRowInfo> {
    world
        .sessions
        .iter()
        .chain(&world.tasks)
        .chain(&world.accounts)
        .chain(&world.pools)
}

/// Where `name` first stands in `text` as whole words, case aside.
fn position(text: &str, name: &str) -> Option<usize> {
    let name = name.trim();
    if name.chars().count() < 3 {
        return None;
    }
    let hay = text.to_lowercase();
    let needle = name.to_lowercase();
    let joins = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let mut from = 0;
    while let Some(at) = hay.get(from..).and_then(|rest| rest.find(&needle)) {
        let start = from + at;
        let end = start + needle.len();
        let before = hay[..start].chars().next_back();
        let after = hay[end..].chars().next();
        if !before.is_some_and(joins) && !after.is_some_and(joins) {
            return Some(start);
        }
        from = end;
    }
    None
}

/// The records `turn` cited, chipped or named, in the order its answer
/// said them (then its question's order, then the cites'), each as it is
/// now.
fn named_in(turn: &Turn, world: Option<&World>) -> Vec<BotRowInfo> {
    let answer = turn.shown.as_deref().unwrap_or_default();
    let mut found: Vec<(usize, BotRowInfo)> = Vec::new();
    let mut add = |row: BotRowInfo, fallback: usize| {
        if row.kind == BotRowKind::Memory || row.name_hidden {
            return;
        }
        if found
            .iter()
            .any(|(_, r)| r.kind == row.kind && r.id == row.id)
        {
            return;
        }
        let name = base_name(&row.title);
        let at = position(answer, name)
            .or_else(|| position(&turn.question, name).map(|p| 10_000 + p))
            .unwrap_or(20_000 + fallback);
        found.push((at, row));
    };
    let cited: Vec<BotRowInfo> = serde_json::from_str(&turn.cites).unwrap_or_default();
    for (n, row) in cited.into_iter().enumerate() {
        add(live(row, world), n);
    }
    let meta: Meta = serde_json::from_str(&turn.entities).unwrap_or_default();
    for (n, chip) in meta.refs.iter().enumerate() {
        if let Some(kind) = super::background::row_kind(chip.kind) {
            let row = super::world::empty_row(kind, chip.id.clone(), chip.name.clone());
            add(live(row, world), 100 + n);
        }
    }
    // Names said in the answer or the question, each of one record only
    // (a name several records share says none of them).
    if let Some(world) = world {
        let all: Vec<&BotRowInfo> = records(world).collect();
        for (n, row) in all.iter().enumerate() {
            let name = base_name(&row.title);
            let shared = all
                .iter()
                .filter(|o| base_name(&o.title).eq_ignore_ascii_case(name))
                .count()
                > 1;
            if shared || row.name_hidden {
                continue;
            }
            if position(answer, name).is_some() || position(&turn.question, name).is_some() {
                add((*row).clone(), 1_000 + n);
            }
        }
    }
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, row)| row).collect()
}

/// `row` as the records hold it now; one no longer read keeps only its
/// kind and name (a state of then never passes as now).
fn live(row: BotRowInfo, world: Option<&World>) -> BotRowInfo {
    // AJ-E3875: an Account kept by its folder's id (before 0.5.9) is now
    // the Account that folder is in.
    if let Some(now) = world.and_then(|w| {
        records(w).find(|r| r.kind == row.kind && (r.id == row.id || r.folders.contains(&row.id)))
    }) {
        return now.clone();
    }
    super::world::empty_row(row.kind, row.id, row.title)
}

/// The other records of each small kind talked about, as they are now.
fn others_of(talked: &[BotRowInfo], world: &World) -> Vec<BotRowInfo> {
    let mut out: Vec<BotRowInfo> = Vec::new();
    let mut kinds: Vec<BotRowKind> = Vec::new();
    for row in talked {
        if !kinds.contains(&row.kind) {
            kinds.push(row.kind);
        }
    }
    for kind in kinds {
        let mut of_kind: Vec<&BotRowInfo> = records(world).filter(|r| r.kind == kind).collect();
        if of_kind.len() > FEW {
            // A large kind (Sessions): the ones in play, open or needing
            // the user, are what "the other one" can mean (the bank's
            // S-C5: rsvp-form at its limit, login-with-google asking).
            of_kind.retain(|r| in_play(r));
            if of_kind.len() > FEW {
                continue;
            }
        }
        for row in &of_kind {
            if out.len() >= OTHERS_MAX {
                return out;
            }
            // A name several records share tells "the other one" nothing.
            let shared = of_kind
                .iter()
                .filter(|o| base_name(&o.title).eq_ignore_ascii_case(base_name(&row.title)))
                .count()
                > 1;
            if !shared && !talked.iter().any(|t| t.kind == row.kind && t.id == row.id) {
                out.push((*row).clone());
            }
        }
    }
    out
}

/// Whether `row` is open or needs the user.
fn in_play(row: &BotRowInfo) -> bool {
    row.state
        .is_some_and(|state| super::check::OPEN.contains(&state))
        || crate::features::bot::tools::StateArg::NeedsYou.holds(row)
}

#[cfg(test)]
#[path = "talked_tests.rs"]
mod tests;
