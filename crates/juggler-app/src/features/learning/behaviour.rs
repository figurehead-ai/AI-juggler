//! What Bot noticed the user do, as Bot memory v2 Events and Patterns
//! (`bot-memory-v2.md` §10a "Learning", 0.5.10, AJ-E3885).
//!
//! Before 0.5.10 an `observed` record carried its counts, days and first
//! and last act: already a Pattern, with no event behind it. Now each act
//! the user did (an observation: opened, pinned, asked, dismissed …) is
//! one occurrence of the registry's `action_observed` event, written
//! through the one write path ([`crate::features::ai::world::gate`]):
//!
//! - **Its bearer is the user** (`user:me`): a feed group is no entity,
//!   so "you skip release posts" is the user's, never a group's. When the
//!   thing acted on is an entity (a project), the event names it in the
//!   role of its kind too, so the walk reaches it.
//! - **One Pattern per thing acted on.** A Pattern is one per (event
//!   kind, subject); the user does many different things, which would
//!   all fold into one count. The general fix is data: an event kind
//!   names the values that tell its subject's doings apart
//!   ([`crate::features::ai::world::pack::EventKind::split_by`]), and the
//!   key functions and the gate read them. `action_observed` splits by
//!   `about`, the observed record's own subject key (subject kind, id and
//!   feed group: what the derivation counts by), so its Pattern and its
//!   `observed` record count the same acts. No kind name is matched in
//!   code.
//! - **Counts carry over:** the first pass after an upgrade reads every
//!   kept observation (90 days, ADR-0042 §7.1) from the cursor
//!   ([`AFTER`]) at 0, so a Pattern's count, distinct days and first and
//!   last act are the acts' own, dated; later passes read only new ones.
//! - **Forget goes with it:** a Pattern is `derived_from` its observed
//!   record's node, so the record's forget (one item, Forget what Bot
//!   learned, decay) takes it in the same transaction; the events of a
//!   thing with no observation and no record left are removed by the next
//!   pass ([`purge_batch`]).
//! - **0.5.11: one Pattern per act too** (`act`, the signal): "You
//!   dismissed “usage” posts in the feed 9 times", never "acted on" with
//!   the opens and dismissals counted as one. The first pass with this
//!   split moves the store onto it ([`resplit_with`]).
//! - Code only, no model; ids and codes in, words composed by code
//!   ("dismissed “release” posts in the feed").

use std::collections::HashSet;
use std::sync::Arc;

use gyrus::{Batch, NewLink, Op};
use juggler_core::storage::Storage;
use juggler_core::storage::memory::reports::Observation;
use juggler_core::storage::memory::world::memory_key;
use serde_json::Value;

use crate::features::ai::world::gate::{Candidate, Provenance, What, Words, Written};
use crate::features::ai::world::{memories, pack};
use crate::state::AppState;

/// The event kind an act is (the registry's row).
pub const ACTION: &str = "action_observed";
/// The module the registry's row names as its source.
const SOURCE: &str = "learning";
/// Where the reader is: the last observation's place (`seq`) read.
pub const AFTER: &str = "learning.events_after";
/// The most observations one pass turns into events.
pub const PER_PASS: usize = 2_000;
/// The most patterns one purge reads.
const PURGE_READ: usize = 500;

/// The subject key an observation's acts count under (the derivation's,
/// [`super::derive::Derived::key`]).
#[must_use]
pub fn about_of(obs: &Observation) -> String {
    format!(
        "observed:{}:{}:{}",
        obs.subject_kind,
        obs.subject_id,
        obs.grp.as_deref().unwrap_or("-")
    )
}

/// A kind word as said mid-sentence: lower case when the kind's plural is
/// ("project"), kept when it isn't ("Account", "App").
fn kind_word(kind: &pack::NodeKind) -> String {
    if kind.plural.chars().next().is_some_and(char::is_lowercase) {
        kind.word.to_lowercase()
    } else {
        kind.word.to_owned()
    }
}

/// What the user did, in words: its verb and what it was on ("dismissed
/// “release” posts in the feed", "opened project “web”"). `name` names
/// an entity id now (`None`: it can't be said, and no event is written).
fn what_of(obs: &Observation, name: &dyn Fn(&str, &str) -> Option<String>) -> Option<String> {
    let verb = super::derive::verb(&obs.signal)?;
    let entity = pack::entity(&obs.subject_kind);
    let named = entity.and_then(|kind| {
        name(kind.name, &obs.subject_id).map(|n| {
            format!(
                "{} {}",
                kind_word(kind),
                crate::features::ai::world::resolve::quoted(&n)
            )
        })
    });
    let group = obs
        .grp
        .as_deref()
        .map(|g| format!("{} posts", crate::features::ai::world::resolve::quoted(g)));
    let thing = match (group, named, entity) {
        (Some(group), Some(named), _) => format!("{group} of {named}"),
        (Some(group), None, None) => format!("{group} in the feed"),
        (None, Some(named), _) => named,
        // An entity that can't be named, or a bare group code: unsaid.
        _ => return None,
    };
    Some(format!("{verb} {thing}"))
}

/// One observation as an `action_observed` candidate; `None` for an act
/// that weighs nothing (a preference saved, an unlearn) or names nothing
/// sayable.
#[must_use]
pub fn candidate(
    obs: &Observation,
    name: &dyn Fn(&str, &str) -> Option<String>,
) -> Option<Candidate> {
    if super::derive::weight(&obs.signal) == 0.0 {
        return None;
    }
    let event = pack::event(ACTION)?;
    let what = what_of(obs, name)?;
    let user = event.roles.iter().find(|r| r.name == event.subject_role)?;
    let mut roles = vec![(
        user.name.to_owned(),
        crate::features::ai::world::link::USER_KEY
            .split_once(':')
            .map_or("", |(_, id)| id)
            .to_owned(),
    )];
    // The thing acted on, in the role of its kind when the event has one.
    if let Some(role) = event
        .roles
        .iter()
        .find(|r| r.name != event.subject_role && r.kind == obs.subject_kind)
    {
        roles.push((role.name.to_owned(), obs.subject_id.clone()));
    }
    Some(Candidate {
        what: What::Event {
            kind: event.name.to_owned(),
            roles,
            qualities: Vec::new(),
            fields: vec![
                (WHAT.to_owned(), Words::trusted(&what)),
                (ABOUT.to_owned(), Words::trusted(&about_of(obs))),
                (ACT.to_owned(), Words::trusted(&obs.signal)),
            ],
        },
        at_ms: obs.at_ms,
        provenance: Provenance::Module {
            name: SOURCE.to_owned(),
            id: format!("observation:{}", obs.seq),
        },
    })
}

/// The event's words field.
const WHAT: &str = "what";
/// The event's split field: the observed subject key.
const ABOUT: &str = "about";
/// The event's other split field: the act's signal.
const ACT: &str = "act";
/// Which split the Patterns and events were written with (0.5.11: by
/// thing and act); a store without it is rebuilt by the next pass.
pub const SPLIT: &str = "learning.events_split";
/// [`SPLIT`]'s value now.
const SPLIT_NOW: &str = "about,act";

/// The Pattern an observation's acts count on.
#[must_use]
pub fn pattern_of(obs: &Observation) -> Option<String> {
    pack::pattern_key_split(
        ACTION,
        crate::features::ai::world::link::USER_KEY,
        &[&about_of(obs), &obs.signal],
    )
}

/// 0.5.11: the store moved to the split by act, once ([`SPLIT`]). Each
/// thing whose Pattern from before the split is still there has its kept
/// observations up to the reader's place (90 days) counted again on the
/// new split, and its old Pattern and events removed, in one write: all
/// or nothing, and [`SPLIT`] is set only once it is stored, so a failed
/// write leaves the store as it was and is tried again on the next pass.
///
/// - **What the user forgot stays forgotten:** a thing whose Pattern
///   they forgot on What Bot remembers has no old Pattern left, so its
///   observations are not read again (later acts may teach it again, as
///   before); one whose learned record they forgot has no observations
///   left. What they corrected is a note of theirs, never touched here.
/// - **Nothing is left without a Pattern:** a thing with no kept
///   observation (older than 90 days) keeps its old Pattern, words and
///   counts. What a moved Pattern loses is only the count of its acts
///   older than the kept observations' 90 days.
///
/// `write` stores the batch (the world model's writer; a test's failing
/// one). Whether the store is on the new split.
fn resplit_with(state: &Arc<AppState>, storage: &Storage, write: &dyn Fn(&Batch) -> bool) -> bool {
    if storage.app_settings().get(SPLIT).ok().flatten().as_deref() == Some(SPLIT_NOW) {
        return true;
    }
    let done = || storage.app_settings().set(SPLIT, SPLIT_NOW).is_ok();
    let reader = storage.world();
    if !reader.installed() {
        return done();
    }
    // The Patterns and events from before the split, by the thing.
    let mut old: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for sort in [pack::Sort::Pattern, pack::Sort::Event] {
        let Some(kind) = sort.node_kind() else {
            continue;
        };
        let mut after = 0;
        loop {
            let page = reader.of_kind(kind, after, PURGE_READ).unwrap_or_default();
            let Some(last) = page.last().map(|r| r.id) else {
                break;
            };
            after = last;
            for row in &page {
                if row.props.get("event").and_then(Value::as_str) != Some(ACTION) {
                    continue;
                }
                let at = |field: &str| {
                    ["same", "fields"]
                        .iter()
                        .find_map(|part| row.props.pointer(&format!("/{part}/{field}")))
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                };
                if at(ACT).is_some() {
                    continue;
                }
                if let Some(about) = at(ABOUT) {
                    old.entry(about).or_default().push(row.key.clone());
                }
            }
        }
    }
    if old.is_empty() {
        return done();
    }
    let after = reader_place(storage);
    let Ok(all) = storage.observations().since(0, super::READ_MAX) else {
        return false;
    };
    let again: Vec<&Observation> = all
        .iter()
        .filter(|o| o.seq <= after && old.contains_key(&about_of(o)))
        .collect();
    let Some((mut batch, counted)) = events_for(state, storage, &again) else {
        return false;
    };
    let moved: HashSet<String> = counted.iter().map(|o| about_of(o)).collect();
    for (about, keys) in &old {
        if moved.contains(about) {
            for key in keys {
                batch.op(Op::Remove { key: key.clone() });
            }
        }
    }
    if !batch.is_empty() && !write(&batch) {
        return false;
    }
    done()
}

/// Where the reader is: the last observation read (0 for none).
fn reader_place(storage: &Storage) -> i64 {
    storage
        .app_settings()
        .get(AFTER)
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0)
}

/// What a thing is called now, for an act's words: a project by its
/// name; another entity by its stored snapshot.
fn name_now(
    storage: &Storage,
    names: &std::collections::HashMap<String, String>,
    kind: &str,
    id: &str,
) -> Option<String> {
    names.get(id).cloned().or_else(|| {
        let key = pack::entity_key(kind, id)?;
        storage
            .world()
            .node(&key)
            .ok()
            .flatten()?
            .props
            .get(juggler_core::storage::memory::world_names::NAME_PROP)
            .and_then(Value::as_str)
            .map(str::to_owned)
    })
}

/// `obs` as events on their Patterns, each Pattern derived from its
/// observed record when there is one (the record's forget takes it): the
/// batch, and the observations it counts. `None` while the world model
/// isn't ready.
fn events_for<'o>(
    state: &Arc<AppState>,
    storage: &Storage,
    obs: &[&'o Observation],
) -> Option<(Batch, Vec<&'o Observation>)> {
    let names = crate::features::projects::names(storage);
    let name = |kind: &str, id: &str| name_now(storage, &names, kind, id);
    let candidates: Vec<(Candidate, &Observation)> = obs
        .iter()
        .filter_map(|o| candidate(o, &name).map(|c| (c, *o)))
        .collect();
    let snap = state.world.ready(state, storage)?;
    let identity = crate::features::ai::world::identity::Identity::load(storage);
    let zone = crate::features::schedule::zone::local();
    let only: Vec<Candidate> = candidates.iter().map(|(c, _)| c.clone()).collect();
    let (mut batch, written) = memories::batch_for(&snap, storage.world(), &identity, &zone, &only);
    let mut counted = Vec::new();
    let mut linked: HashSet<String> = HashSet::new();
    for ((_, o), w) in candidates.iter().zip(&written) {
        if !matches!(w, Written::Added(_) | Written::Counted(_)) {
            continue;
        }
        counted.push(*o);
        let Some(pattern) = pattern_of(o) else {
            continue;
        };
        if !linked.insert(pattern.clone()) {
            continue;
        }
        if let Ok(Some(record)) = storage.memory().current(&about_of(o)) {
            batch.link(NewLink::new(
                &pattern,
                DERIVED_FROM,
                &memory_key(&record.subject_id),
                SOURCE,
            ));
        }
    }
    drop(snap);
    Some((batch, counted))
}

/// What one pass did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Passed {
    /// Observations read.
    pub read: usize,
    /// Events added or counted.
    pub counted: usize,
    /// Nodes removed (a forgotten thing's).
    pub removed: usize,
}

/// The observations after the cursor, as Events and Patterns (see the
/// module), then the forgotten things' events removed. Nothing is written
/// while learning is off (what was written is kept until forgotten).
pub fn pass(state: &Arc<AppState>, storage: &Storage, now_ms: i64) -> Passed {
    pass_with(state, storage, now_ms, &|batch| {
        state.world.write(state, storage, batch, now_ms).is_ok()
    })
}

/// [`pass`], its writes through `write` (a test's failing one).
fn pass_with(
    state: &Arc<AppState>,
    storage: &Storage,
    now_ms: i64,
    write: &dyn Fn(&Batch) -> bool,
) -> Passed {
    let mut out = Passed {
        removed: purge(state, storage, now_ms),
        ..Passed::default()
    };
    if !super::enabled(storage) {
        return out;
    }
    // 0.5.11: nothing is counted on the new split before the store is on
    // it (a count read again after a failed move would count twice).
    if !resplit_with(state, storage, write) {
        return out;
    }
    let after = reader_place(storage);
    let Ok(all) = storage.observations().since(0, super::READ_MAX) else {
        return out;
    };
    let mut new: Vec<&Observation> = all.iter().filter(|o| o.seq > after).collect();
    new.sort_by_key(|o| o.seq);
    new.truncate(PER_PASS);
    let Some(last) = new.last().map(|o| o.seq) else {
        return out;
    };
    out.read = new.len();
    let Some((batch, counted)) = events_for(state, storage, &new) else {
        return out;
    };
    out.counted = counted.len();
    if !batch.is_empty() {
        let _ = state.world.write_counted(state, storage, &batch, now_ms);
    }
    let _ = storage.app_settings().set(AFTER, &last.to_string());
    out
}

/// 0.5.11: [`pass`] with a failing write, for the move to the split by
/// act ([`resplit_with`]): nothing changes and the move is tried again.
#[cfg(test)]
pub(crate) fn pass_failing(state: &Arc<AppState>, storage: &Storage, now_ms: i64) -> Passed {
    pass_with(state, storage, now_ms, &|_| false)
}

/// The link from a Pattern to the record it was learned with.
const DERIVED_FROM: &str = "derived_from";
/// Removes the behaviour Patterns and events of things the user has no
/// observation and no observed record about any more: what Forget and
/// Forget what Bot learned left (the record's forget takes the Pattern;
/// its events wait for this). How many nodes went.
fn purge(state: &Arc<AppState>, storage: &Storage, now_ms: i64) -> usize {
    let reader = storage.world();
    if !reader.installed() {
        return 0;
    }
    let held: HashSet<String> = storage
        .observations()
        .since(0, super::READ_MAX)
        .unwrap_or_default()
        .iter()
        // An unlearn holds the subject's place, not an act.
        .filter(|o| super::derive::weight(&o.signal) != 0.0)
        .map(about_of)
        .collect();
    let mut rows = Vec::new();
    for sort in [pack::Sort::Pattern, pack::Sort::Event] {
        let Some(kind) = sort.node_kind() else {
            continue;
        };
        let mut after = 0;
        loop {
            let page = reader.of_kind(kind, after, PURGE_READ).unwrap_or_default();
            let Some(last) = page.last().map(|r| r.id) else {
                break;
            };
            after = last;
            rows.extend(page);
        }
    }
    let batch = purge_batch(&rows, &held, &|about| {
        storage.memory().current(about).ok().flatten().is_some()
    });
    let n = batch.ops.len();
    if n > 0 {
        let _ = state.world.write_counted(state, storage, &batch, now_ms);
    }
    n
}

/// The removals for a purge (the next pass): each `action_observed` Pattern or event
/// (`rows`) whose `about` (a Pattern's `same`, an event's `fields`) is
/// neither among the observations `held` nor a kept record (`kept`).
#[must_use]
pub fn purge_batch<S: std::hash::BuildHasher>(
    rows: &[gyrus::NodeRow],
    held: &HashSet<String, S>,
    kept: &dyn Fn(&str) -> bool,
) -> Batch {
    let mut batch = Batch::new();
    for row in rows {
        if row.props.get("event").and_then(Value::as_str) != Some(ACTION) {
            continue;
        }
        let Some(about) = ["/same/about", "/fields/about"]
            .iter()
            .find_map(|at| row.props.pointer(at).and_then(Value::as_str))
        else {
            continue;
        };
        if held.contains(about) || kept(about) {
            continue;
        }
        batch.op(Op::Remove {
            key: row.key.clone(),
        });
    }
    batch
}
