//! Bot memory v2 §5, §8.3 (0.5.10): an entity's **lifecycle**, by its
//! kind's row (`dormant_after`, `retire_when`, in days).
//!
//! 1. **Missing.** An entity node the app's records no longer hold is
//!    marked missing at that moment (`props.missing_since`): one write,
//!    when it goes.
//! 2. **Retired** when its source has been gone for its kind's
//!    `retire_when`: closed (`valid_to`, so it is out of every read) with
//!    its name snapshot kept, so it can be shown as what it was, never "A
//!    account". The memories only about it go with it (closed too), except
//!    what the user stated, which only the user forgets.
//! 3. **Dormant** when unseen for its kind's `dormant_after` but not known
//!    to be gone (a kind whose records are read up to a cap, such as the
//!    newest tasks): archived, out of walks; any write or use brings it
//!    back.
//!
//! An entity the records hold again is written back whole by the sync
//! ([`super::sync`]): its marks cleared, reopened, out of the archive.
//! Nothing here asks a model; every rule is the registry's row.

use std::collections::BTreeSet;

use gyrus::{Authority, Batch, Op, Snapshot};
use juggler_core::storage::Storage;
use juggler_core::storage::memory::world_names::StoredEntity;

use super::identity::Identity;
use super::pack;
use super::sync::{Known, rewrite, seen};
use crate::features::bot::dto::BotRowKind;
use crate::features::bot::world::World;

/// When the records stopped holding it (epoch ms).
pub const MISSING_SINCE: &str = "missing_since";
/// When it went dormant (epoch ms).
pub const DORMANT_SINCE: &str = "dormant_since";
/// When it was retired (epoch ms).
pub const RETIRED_AT: &str = "retired_at";
/// The lifecycle marks (cleared when the records hold it again).
pub const LIFE_PROPS: [&str; 3] = [MISSING_SINCE, DORMANT_SINCE, RETIRED_AT];

/// One day, ms.
const DAY_MS: f64 = 86_400_000.0;

/// The links that make a memory about an entity.
const ABOUT_LINKS: [&str; 2] = ["about", "involves"];

/// What one lifecycle pass did (counts only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lived {
    /// Entities marked missing.
    pub missing: usize,
    /// Entities made dormant.
    pub dormant: usize,
    /// Entities retired.
    pub retired: usize,
    /// Memories closed with them.
    pub closed: usize,
}

/// What the app's records hold now, as entity keys: what the sync sees
/// ([`seen`]: every listed record, each folder), every Account and App
/// kept (a list may leave one out); and the kinds whose list is whole,
/// so a node absent from it is gone (the tasks are read up to a cap).
#[derive(Debug, Default)]
pub struct Presence {
    keys: BTreeSet<String>,
    partial: BTreeSet<&'static str>,
}

impl Presence {
    /// What `world` and `storage` hold now.
    #[must_use]
    pub fn read(storage: &Storage, world: &World, identity: &Identity) -> Self {
        let mut keys: BTreeSet<String> = seen(world, identity).0.into_keys().collect();
        let rows = |row: BotRowKind| pack::entity_of_row(row.wire()).map(|k| k.name);
        if let Some(account) = rows(BotRowKind::Account) {
            for sub in storage.subscriptions().list().unwrap_or_default() {
                keys.extend(identity.key(account, &sub.id));
            }
        }
        if let Some(app) = rows(BotRowKind::App) {
            for row in storage.apps().list().unwrap_or_default() {
                keys.extend(identity.key(app, &row.id));
            }
        }
        let mut partial = BTreeSet::new();
        if world.tasks_beyond > 0
            && let Some(task) = rows(BotRowKind::Task)
        {
            partial.insert(task);
        }
        Self { keys, partial }
    }

    /// With these keys held and these kinds partly listed (a test's).
    #[must_use]
    pub fn of(keys: impl IntoIterator<Item = String>, partial: &[&'static str]) -> Self {
        Self {
            keys: keys.into_iter().collect(),
            partial: partial.iter().copied().collect(),
        }
    }

    /// The records hold `key`.
    #[must_use]
    pub fn holds(&self, key: &str) -> bool {
        self.keys.contains(key)
    }

    /// A node of `kind` absent from the records is gone (its list is
    /// whole).
    #[must_use]
    pub fn whole(&self, kind: &str) -> bool {
        !self.partial.contains(kind)
    }
}

/// A stored entity's registered kind and its record's id (its `id` prop,
/// else its key after the kind).
pub(super) fn kind_and_id(entity: &StoredEntity) -> Option<(&'static pack::NodeKind, &str)> {
    let kind = pack::entity(&entity.kind)?;
    let id = entity
        .prop("id")
        .or_else(|| entity.key.split_once(':').map(|(_, rest)| rest))?;
    Some((kind, id))
}

/// A stored entity's node written again with one more mark.
fn marked(entity: &StoredEntity, mark: &str, now: i64) -> Option<gyrus::NewNode> {
    let (kind, id) = kind_and_id(entity)?;
    let mut props = entity.props.as_object().cloned().unwrap_or_default();
    props.insert(mark.to_owned(), serde_json::json!(now));
    Some(rewrite(
        kind.name,
        id,
        &entity.key,
        serde_json::Value::Object(props),
    ))
}

/// Days from `since` to `now`.
#[expect(
    clippy::cast_precision_loss,
    reason = "a span of days: whole milliseconds well inside f64's range"
)]
fn days(since: i64, now: i64) -> f64 {
    (now - since) as f64 / DAY_MS
}

/// The lifecycle writes for the stored entities `known` holds (see the
/// module), and their counts.
#[must_use]
pub fn batch(
    known: &Known<'_>,
    presence: &Presence,
    snap: Option<&Snapshot>,
    pack: &gyrus::Pack,
    now: i64,
) -> (Batch, Lived) {
    let mut out = Batch::new();
    let mut lived = Lived::default();
    let mut retired: Vec<&str> = Vec::new();
    for entity in known.all() {
        let Some(kind) = pack::entity(&entity.kind) else {
            continue;
        };
        if entity.valid_to.is_some_and(|to| to <= now) || presence.holds(&entity.key) {
            continue;
        }
        if kind.dormant_after.is_none() && kind.retire_when.is_none() {
            continue;
        }
        let Some(since) = entity.time(MISSING_SINCE) else {
            if let Some(node) = marked(entity, MISSING_SINCE, now) {
                out.node(node);
                lived.missing += 1;
            }
            continue;
        };
        let gone = days(since, now);
        if kind.retire_when.is_some_and(|d| gone >= d) && presence.whole(kind.name) {
            if let Some(node) = marked(entity, RETIRED_AT, now) {
                out.node(node).op(Op::Close {
                    key: entity.key.clone(),
                    at: now,
                });
                retired.push(&entity.key);
                lived.retired += 1;
            }
        } else if kind.dormant_after.is_some_and(|d| gone >= d)
            && !entity.archived
            && entity.time(DORMANT_SINCE).is_none()
            && let Some(node) = marked(entity, DORMANT_SINCE, now)
        {
            out.node(node).op(Op::Archive {
                key: entity.key.clone(),
            });
            lived.dormant += 1;
        }
    }
    for key in memories_of(&retired, snap, pack) {
        out.op(Op::Close { key, at: now });
        lived.closed += 1;
    }
    (out, lived)
}

/// The memories about only these entities (every `about` or `involves`
/// link of theirs ends at one of them), but none the user stated: they
/// go with them.
fn memories_of(entities: &[&str], snap: Option<&Snapshot>, pack: &gyrus::Pack) -> Vec<String> {
    let Some(snap) = snap else {
        return Vec::new();
    };
    let ends: BTreeSet<gyrus::NodeId> = entities.iter().filter_map(|k| snap.id_of(k)).collect();
    let links: Vec<u16> = ABOUT_LINKS
        .iter()
        .filter_map(|l| pack.link_index(l))
        .collect();
    let mut out = BTreeSet::new();
    for end in &ends {
        for link in &links {
            for edge in snap.inward(*end, *link) {
                let Some(entry) = snap.node(edge.other) else {
                    continue;
                };
                if entry.authority == Authority::User || entry.valid_to.is_some() {
                    continue;
                }
                let only_these = links
                    .iter()
                    .flat_map(|l| snap.out(edge.other, *l))
                    .all(|e| ends.contains(&e.other));
                if only_these {
                    out.insert(entry.key.to_string());
                }
            }
        }
    }
    out.into_iter().collect()
}
