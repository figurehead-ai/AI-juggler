//! Bot memory v2 §12 steps 1–3 (0.5.10): the **one-time move** of the
//! world model onto one key per thing, an upkeep step guarded by the app
//! setting [`SETTING`] (it runs until it has run once, then never again).
//!
//! 1. **Re-key.** Every node an alias keys (the 0.5.7–0.5.9
//!    `account:<folder>` nodes) is merged into its Account's node through
//!    the folder → Account map ([`super::identity`]): its links and uses
//!    move over, the folder id and the old key become the Account node's
//!    aliases. The folder itself is a `profile` entity, written by the sync
//!    with its `uses_account` link.
//! 2. **Outcomes.** The intensity and valence 0.5.7–0.5.9 folded into
//!    entities can't be split back into their events, so they are
//!    cleared, and the notices' reader starts over
//!    ([`super::outcomes::AFTER`]): the notices still kept are replayed
//!    through the write path, onto the canonical keys, by when each
//!    happened.
//! 3. **Names.** Every entity the records no longer hold gets a name
//!    snapshot from any record that survives (a removed folder's name, an
//!    Account's or App's stored name); one with none is retired. A retired
//!    or unmatched one named like a live one of its kind gets a
//!    `maybe_same` link: a candidate only, never merged on a name.
//!
//! It is idempotent: run again, it finds nothing to move, name or clear.
//! After it has run, each upkeep pass still merges any node a writer keyed
//! by an alias ([`merge_aliased`]), so none lingers.

use std::collections::{BTreeMap, BTreeSet};

use gyrus::{Batch, NewLink, Op, Snapshot};
use juggler_core::storage::Storage;
use juggler_core::storage::memory::world_names::{NAME_AS_OF_PROP, NAME_PROP, StoredEntity};

use super::identity::Identity;
use super::lifecycle::{Presence, RETIRED_AT};
use super::link::pointer;
use super::pack;
use super::sync::{Known, rewrite, seen};
use crate::features::ai::memory::RedactionSecrets;
use crate::features::bot::world::World;
use crate::state::AppState;

/// The app setting that says the move is done ("1").
pub const SETTING: &str = "world.identity_v2";

/// The link a name match makes (§5: a candidate, never a merge).
const MAYBE_SAME: &str = "maybe_same";

/// What one run did (counts only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Migrated {
    /// The one-time move ran in this pass.
    pub ran: bool,
    /// Alias-keyed nodes merged into their canonical node.
    pub merged: usize,
    /// Entity nodes whose outcome numbers were cleared.
    pub cleared: usize,
    /// Entities given a name snapshot from a surviving record.
    pub named: usize,
    /// Entities retired: no record names them.
    pub retired: usize,
    /// `maybe_same` candidate links written.
    pub candidates: usize,
}

/// The merges of every node an alias keys into its canonical node, the
/// canonical node written first (with the aliases it is found by), and
/// how many.
#[must_use]
pub fn merges(identity: &Identity, known: &Known<'_>, now: i64) -> (Batch, usize) {
    let mut batch = Batch::new();
    let mut merged = 0;
    let mut written: BTreeSet<&str> = BTreeSet::new();
    for (from, to, _) in identity.moved() {
        if known.get(from).is_none() {
            continue;
        }
        let Some(kind) = pack::kind_of_key(to) else {
            continue;
        };
        if written.insert(to) {
            let stored = known.get(to);
            let id = stored
                .and_then(|s| s.prop("id"))
                .or_else(|| to.split_once(':').map(|(_, rest)| rest))
                .unwrap_or_default();
            let mut node = if let Some(stored) = stored {
                rewrite(kind.name, id, to, stored.props.clone())
            } else {
                let mut node = pointer(kind.name, id, now);
                to.clone_into(&mut node.key);
                node
            };
            node.aliases = identity.aliases_of(to);
            batch.node(node);
        }
        batch.op(Op::Merge {
            from: from.to_owned(),
            into: to.to_owned(),
        });
        merged += 1;
    }
    (batch, merged)
}

/// A record's stored name for an entity a module keeps: one read per
/// module, keyed by the registry's `name_from`.
type RecordName = fn(&Storage, &str) -> Option<String>;

/// The modules whose records still name an entity they no longer list.
const RECORD_NAMES: &[(&str, RecordName)] = &[("accounts", account_name), ("apps", app_name)];

fn account_name(storage: &Storage, id: &str) -> Option<String> {
    storage.subscriptions().get(id).ok().flatten()?.name
}

fn app_name(storage: &Storage, id: &str) -> Option<String> {
    storage.apps().get(id).ok().flatten()?.label
}

/// The name any surviving record gives `entity`: its kind's module's
/// record, then an alias's (a removed folder's name).
fn surviving_name(storage: &Storage, identity: &Identity, entity: &StoredEntity) -> Option<String> {
    let kind = pack::entity(&entity.kind)?;
    let id = entity
        .prop("id")
        .or_else(|| entity.key.split_once(':').map(|(_, rest)| rest))?;
    RECORD_NAMES
        .iter()
        .filter(|(name, _)| !kind.name_from.is_empty() && *name == kind.name_from)
        .find_map(|(_, read)| read(storage, id))
        .or_else(|| identity.alias_name(&entity.key).map(str::to_owned))
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty())
}

/// Step 3's writes: each entity the records no longer hold and that has
/// no name gets one from a surviving record, or is retired; then a
/// `maybe_same` link from each such node to a live one of its kind with
/// the same name.
fn names(
    storage: &Storage,
    identity: &Identity,
    known: &Known<'_>,
    presence: &Presence,
    now: i64,
) -> (Batch, Migrated) {
    let mut batch = Batch::new();
    let mut counts = Migrated::default();
    let mut live: BTreeMap<(&str, String), &str> = BTreeMap::new();
    for entity in known.all() {
        if presence.holds(&entity.key)
            && let Some(name) = entity.name()
        {
            live.insert((entity.kind.as_str(), gyrus::normalise(name)), &entity.key);
        }
    }
    for entity in known.all() {
        let Some(kind) = pack::entity(&entity.kind) else {
            continue;
        };
        if kind.retire_when.is_none() || presence.holds(&entity.key) || entity.valid_to.is_some() {
            continue;
        }
        let name = entity
            .name()
            .map(str::to_owned)
            .or_else(|| surviving_name(storage, identity, entity));
        let mut props = entity.props.as_object().cloned().unwrap_or_default();
        let id = entity
            .prop("id")
            .or_else(|| entity.key.split_once(':').map(|(_, rest)| rest))
            .unwrap_or_default();
        match &name {
            Some(name) if entity.name().is_none() => {
                props.insert(NAME_PROP.to_owned(), serde_json::json!(name));
                props.insert(NAME_AS_OF_PROP.to_owned(), serde_json::json!(now));
                batch.node(rewrite(
                    kind.name,
                    id,
                    &entity.key,
                    serde_json::Value::Object(props),
                ));
                counts.named += 1;
            }
            Some(_) => {}
            None => {
                props.insert(RETIRED_AT.to_owned(), serde_json::json!(now));
                let node = rewrite(kind.name, id, &entity.key, serde_json::Value::Object(props));
                batch.node(node).op(Op::Close {
                    key: entity.key.clone(),
                    at: now,
                });
                counts.retired += 1;
            }
        }
        // Only one named now: a name kept before had its chance.
        if entity.name().is_none()
            && let Some(name) = &name
            && let Some(other) = live.get(&(entity.kind.as_str(), gyrus::normalise(name)))
            && *other != entity.key
        {
            batch.link(NewLink::new(&entity.key, MAYBE_SAME, other, "identity"));
            counts.candidates += 1;
        }
    }
    (batch, counts)
}

/// The live names the records give, onto the stored nodes they name, so
/// step 3 matches a retired node against a live one already named.
fn with_live_names<'s>(mut known: Known<'s>, world: &World, identity: &Identity) -> Known<'s> {
    let (nodes, _) = seen(world, identity);
    known.name_from(nodes.into_iter().filter_map(|(k, s)| Some((k, s.name?))));
    known
}

/// Writes `batch` as it is (its keys already canonical, its merges named
/// by their alias keys on purpose).
fn write(
    state: &AppState,
    storage: &Storage,
    graph: &gyrus::Graph,
    batch: &Batch,
    now: i64,
) -> usize {
    let Some(writer) = state.world.writer(state) else {
        return 0;
    };
    if batch.is_empty() {
        return 0;
    }
    storage
        .memory()
        .write_world(writer, &RedactionSecrets, graph, batch, now)
        .map_or(0, |w| w.accepted)
}

/// Every node a writer keyed by an alias, merged into its canonical node
/// (each upkeep pass, once the move is done): the number merged.
pub fn merge_aliased(state: &AppState, storage: &Storage, graph: &gyrus::Graph, now: i64) -> usize {
    let identity = Identity::load(storage);
    let snap: Option<std::sync::Arc<Snapshot>> = graph.snapshot().ok();
    let any = identity
        .moved()
        .any(|(from, _, _)| snap.as_ref().is_some_and(|s| s.id_of(from).is_some()));
    if !any {
        return 0;
    }
    let known = Known::read(storage, snap.as_deref());
    let (batch, merged) = merges(&identity, &known, now);
    write(state, storage, graph, &batch, now);
    merged
}

/// The step (see the module): the one-time move while [`SETTING`] isn't
/// set, then only [`merge_aliased`]. Needs the records (`world`) to tell
/// what is gone: without them it merges and waits for the next pass.
pub fn step(state: &AppState, graph: &gyrus::Graph, world: Option<&World>, now: i64) -> Migrated {
    let Ok(storage) = state.storage.lock() else {
        return Migrated::default();
    };
    if !storage.world().installed() {
        return Migrated::default();
    }
    let _ = storage.world().ensure(graph);
    let done = storage
        .app_settings()
        .get(SETTING)
        .ok()
        .flatten()
        .is_some_and(|v| v == "1");
    if done {
        return Migrated {
            merged: merge_aliased(state, &storage, graph, now),
            ..Migrated::default()
        };
    }
    let Some(world) = world else {
        return Migrated {
            merged: merge_aliased(state, &storage, graph, now),
            ..Migrated::default()
        };
    };
    run(state, &storage, graph, world, now)
}

/// The one-time move itself (see the module), then [`SETTING`] set.
pub fn run(
    state: &AppState,
    storage: &Storage,
    graph: &gyrus::Graph,
    world: &World,
    now: i64,
) -> Migrated {
    let mut out = Migrated {
        ran: true,
        ..Migrated::default()
    };
    let identity = Identity::load(storage);
    // 1. Re-key through the aliases.
    out.merged = merge_aliased(state, storage, graph, now);
    // 2. The folded outcomes cleared; the notices replayed from the start.
    let kinds: Vec<&str> = pack::entity_kinds().collect();
    out.cleared = storage.memory().clear_world_outcomes(&kinds).unwrap_or(0);
    if out.cleared > 0 {
        let _ = storage.app_settings().set(super::outcomes::AFTER, "0");
    }
    let _ = storage.world().ensure(graph);
    // 3. Names from surviving records, or retired.
    let snap = graph.snapshot().ok();
    let known = with_live_names(Known::read(storage, snap.as_deref()), world, &identity);
    let presence = Presence::read(storage, world, &identity);
    let (batch, counts) = names(storage, &identity, &known, &presence, now);
    drop(snap);
    write(state, storage, graph, &batch, now);
    out.named = counts.named;
    out.retired = counts.retired;
    out.candidates = counts.candidates;
    let _ = storage.app_settings().set(SETTING, "1");
    out
}

#[cfg(test)]
#[path = "migrate_tests.rs"]
mod tests;
