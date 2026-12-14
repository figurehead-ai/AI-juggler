//! The entities as the app's records hold them now (ADR-0038 §2; Bot
//! memory v2 §5, 0.5.10): one pointer node per thing, keyed through
//! [`super::identity`], linked as the records relate them, each with its
//! **name snapshot**.
//!
//! - **Pointers with a name.** A node holds no state and no words in the
//!   keyword index: what it is doing is read live ([`super::resolve`]).
//!   It does keep its name as the records last gave it (`props.name`,
//!   `props.name_as_of`), so a node whose source is gone still reads as
//!   itself, and is shown or retired on purpose, never "A account". A name
//!   is a record's name (a session's, a project's, a folder's), through
//!   the records' guard, never a transcript's words; a name the guard hid
//!   isn't kept.
//! - **Written on change only:** a new entity, a new name, or one back
//!   after it went missing, dormant or retired ([`super::lifecycle`]);
//!   a sync over an unchanged world writes nothing.
//! - **A folder is a profile:** each sign-in folder is a `profile` entity
//!   linked `uses_account` to the Account it is signed in to
//!   ([`super::identity::Identity::alias_entities`]).

use std::collections::{BTreeMap, BTreeSet};

use gyrus::{Batch, NewLink, NewNode, Snapshot};
use juggler_core::storage::Storage;
use juggler_core::storage::memory::world_names::{NAME_AS_OF_PROP, NAME_PROP, StoredEntity};

use super::identity::Identity;
use super::lifecycle::LIFE_PROPS;
use super::link::pointer;
use super::pack::{self, Aliases as _, Field};
use crate::features::bot::dto::BotRowInfo;
use crate::features::bot::world::{NAME_MAX, World};

/// One entity as the records give it now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    /// Its kind.
    pub kind: &'static str,
    /// Its id (the strong one).
    pub id: String,
    /// Its name, when a record names it (and the guard left it).
    pub name: Option<String>,
}

/// What the store holds of the entities, beside the index: their props
/// and lifecycle columns, by key.
#[derive(Debug, Default)]
pub struct Known<'s> {
    snap: Option<&'s Snapshot>,
    stored: BTreeMap<String, StoredEntity>,
}

impl<'s> Known<'s> {
    /// The index and the stored entity nodes.
    #[must_use]
    pub fn read(storage: &Storage, snap: Option<&'s Snapshot>) -> Self {
        let kinds: Vec<&str> = pack::entity_kinds().collect();
        let stored = storage
            .world()
            .nodes_of(&kinds)
            .unwrap_or_default()
            .into_iter()
            .map(|n| (n.key.clone(), n))
            .collect();
        Self { snap, stored }
    }

    /// The stored node keyed `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&StoredEntity> {
        self.stored.get(key)
    }

    /// Every stored entity node.
    pub fn all(&self) -> impl Iterator<Item = &StoredEntity> {
        self.stored.values()
    }

    /// These live names on the stored nodes they name that hold none yet
    /// (read only: nothing is written).
    pub fn name_from(&mut self, names: impl IntoIterator<Item = (String, String)>) {
        for (key, name) in names {
            if let Some(stored) = self.stored.get_mut(&key)
                && stored.name().is_none()
                && let Some(props) = stored.props.as_object_mut()
            {
                props.insert(NAME_PROP.to_owned(), serde_json::json!(name));
            }
        }
    }

    /// The index holds `key`.
    fn indexed(&self, key: &str) -> bool {
        self.snap.is_some_and(|s| s.id_of(key).is_some())
    }
}

/// A record's name as a snapshot: trimmed, `None` when empty, hidden by
/// the guard, or longer than a record's name can be (that is no name).
fn name_of(name: Option<&str>, hidden: bool) -> Option<String> {
    let name = name?.trim();
    (!hidden && !name.is_empty() && name.chars().count() <= NAME_MAX).then(|| name.to_owned())
}

/// The id a record's `field` holds, and the name the record gives it.
fn field_of(row: &BotRowInfo, field: Field) -> Option<(&str, Option<&str>)> {
    match field {
        Field::Project => Some((row.project_id.as_deref()?, row.project.as_deref())),
        Field::App => Some((row.app_id.as_deref()?, row.app_label.as_deref())),
        Field::Pool => Some((row.pool_id.as_deref()?, row.pool.as_deref())),
    }
}

/// A link between two entities: (source key, link kind, target key).
pub type Link = (String, &'static str, String);

/// The entities the records hold now, by canonical key, and the links
/// between them (each once).
#[must_use]
pub fn seen(world: &World, identity: &Identity) -> (BTreeMap<String, Seen>, Vec<Link>) {
    let mut nodes: BTreeMap<String, Seen> = BTreeMap::new();
    let mut add = |kind: &'static str, id: &str, name: Option<String>| -> Option<String> {
        let key = identity.key(kind, id)?;
        let strong = identity
            .strong_id(kind, id)
            .unwrap_or_else(|| id.to_owned());
        let entry = nodes.entry(key.clone()).or_insert(Seen {
            kind,
            id: strong,
            name: None,
        });
        if entry.name.is_none() {
            entry.name = name;
        }
        Some(key)
    };
    let mut links: Vec<Link> = Vec::new();
    if let Some(project) =
        pack::entity_of_row(crate::features::bot::dto::BotRowKind::Project.wire())
    {
        for named in &world.projects {
            add(project.name, &named.id, name_of(Some(&named.name), false));
        }
    }
    // Bot memory v2 §4: each record's kind and links come from the
    // registry (its row kind's entity, the predicates' `from_records`).
    let rows = world
        .pools
        .iter()
        .chain(&world.sessions)
        .chain(&world.tasks)
        .chain(&world.accounts);
    for row in rows {
        let Some(kind) = pack::entity_of_row(row.kind.wire()) else {
            continue;
        };
        let Some(own) = add(
            kind.name,
            &row.id,
            name_of(Some(&row.title), row.name_hidden),
        ) else {
            continue;
        };
        for (link, object, field) in pack::record_links(kind.name) {
            if let Some((id, name)) = field_of(row, field)
                && let Some(other) = add(object, id, name_of(name, false))
            {
                links.push((own.clone(), link, other));
            }
        }
    }
    // §5: each sign-in folder is a profile, linked to its Account.
    for alias in identity.alias_entities().filter(|a| !a.gone) {
        let Some(own) = add(alias.kind, alias.id, name_of(Some(alias.name), false)) else {
            continue;
        };
        if let Some((link, kind, strong)) = alias.names
            && let Some(of) = pack::entity(kind).and_then(|k| add(k.name, strong, None))
        {
            links.push((own, link, of));
        }
    }
    let mut once = BTreeSet::new();
    links.retain(|l| once.insert(l.clone()));
    (nodes, links)
}

/// A stored entity's node written again with these props, changing
/// nothing else of it: its tier, priority, salience and time stay (a
/// write only ever raises them, so the lowest keeps them).
#[must_use]
pub fn rewrite(kind: &str, id: &str, key: &str, props: serde_json::Value) -> NewNode {
    let mut node = pointer(kind, id, 0);
    key.clone_into(&mut node.key);
    node.props = props;
    node.tier = gyrus::Tier::Short;
    node.priority = 0;
    node.salience = 0.0;
    node
}

/// A seen entity's node, with its name snapshot and none of the
/// lifecycle marks (it is here now).
fn node(key: &str, seen: &Seen, stored: Option<&StoredEntity>, now: i64) -> NewNode {
    let fresh = pointer(seen.kind, &seen.id, now);
    let mut props = stored
        .and_then(|s| s.props.as_object().cloned())
        .unwrap_or_default();
    for life in LIFE_PROPS {
        props.remove(life);
    }
    if let Some(fresh) = fresh.props.as_object() {
        props.extend(fresh.clone());
    }
    let named = stored.and_then(StoredEntity::name);
    match (&seen.name, named) {
        (Some(name), old) if old != Some(name.as_str()) => {
            props.insert(NAME_PROP.to_owned(), serde_json::json!(name));
            props.insert(NAME_AS_OF_PROP.to_owned(), serde_json::json!(now));
        }
        _ => {}
    }
    let props = serde_json::Value::Object(props);
    if stored.is_some() {
        // A rewrite never makes the node look fresh, nor moves its tier.
        return rewrite(seen.kind, &seen.id, key, props);
    }
    NewNode {
        key: key.to_owned(),
        props,
        ..fresh
    }
}

/// A stored node the records hold again, or under a new name: it is
/// written again (a new name; back from missing, dormant or retired).
fn changed(seen: &Seen, stored: &StoredEntity) -> bool {
    let renamed = seen
        .name
        .as_deref()
        .is_some_and(|n| stored.name() != Some(n));
    let marked = LIFE_PROPS.iter().any(|p| stored.props.get(*p).is_some());
    renamed || marked || stored.archived || stored.valid_to.is_some()
}

/// `true` when `snap` has the link.
fn has_link(snap: Option<&Snapshot>, pack: &gyrus::Pack, src: &str, link: &str, dst: &str) -> bool {
    let Some(snap) = snap else {
        return false;
    };
    let (Some(s), Some(d), Some(l)) = (snap.id_of(src), snap.id_of(dst), pack.link_index(link))
    else {
        return false;
    };
    snap.out(s, l).iter().any(|e| e.other == d)
}

/// The writes the store lacks for the entities the records hold now (see
/// the module): nothing for an unchanged world.
#[must_use]
pub fn entities_batch(
    world: &World,
    identity: &Identity,
    known: &Known<'_>,
    pack: &gyrus::Pack,
    now: i64,
) -> Batch {
    let (nodes, links) = seen(world, identity);
    let mut batch = Batch::new();
    for (key, seen) in &nodes {
        match known.get(key) {
            Some(stored) if !changed(seen, stored) => {}
            None if known.indexed(key) => {}
            stored => {
                batch.node(node(key, seen, stored, now));
            }
        }
    }
    for (src, link, dst) in links {
        if !has_link(known.snap, pack, &src, link, &dst) {
            batch.link(NewLink::new(&src, link, &dst, "records"));
        }
    }
    batch
}

/// [`entities_batch`] over what `storage` holds now (its aliases, its
/// stored nodes).
#[must_use]
pub fn batch(
    storage: &Storage,
    snap: Option<&Snapshot>,
    pack: &gyrus::Pack,
    world: &World,
    now: i64,
) -> Batch {
    let identity = Identity::load(storage);
    let known = Known::read(storage, snap);
    entities_batch(world, &identity, &known, pack, now)
}
