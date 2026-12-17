//! Bot memory v2 §5 (0.5.10): **one key per thing.**
//!
//! An entity is keyed by its kind's strong key only (an Account by its
//! own id, `acct:<vendor>:<hash>`), never by a name. The other ids that
//! name it are **aliases**, read from the module that knows them (the
//! registry's alias spaces, [`super::pack::alias_kinds`]): a sign-in
//! folder's id names the Account the folder was last read as, even a
//! removed folder's, which older memory still names.
//!
//! - **One function for every write:** [`Identity::key`] turns any id a
//!   record holds (a notice's folder, a runway's, a need's) into the
//!   entity's canonical key before anything is written. Bot memory's write
//!   path calls it for every role of a candidate.
//! - **Every world write is made canonical** ([`canonical_for`], in
//!   [`super::WorldModel::write`]): a node or link a writer still keys by
//!   an alias (`account:<folder>`) lands on its Account's node instead, so
//!   the old folder-keyed nodes the maintainer's memory screen showed as
//!   "A account" can't come back.
//! - **The alias id is an entity too:** a folder is a `profile` (its own
//!   Desktop or CLI App), linked `uses_account` to the Account it names
//!   ([`Identity::alias_entities`], written by [`super::sync`]).
//! - Never merged on a name: a name match is at most a `maybe_same` link
//!   ([`super::migrate`]).

use std::collections::BTreeMap;

use gyrus::{Batch, Op};
use juggler_core::storage::Storage;
use juggler_core::storage::memory::world as stored;
use juggler_core::storage::memory::world_names::{NAME_AS_OF_PROP, NAME_PROP};

use super::pack::{self, AliasKind, AliasMap, Aliases};

/// One id of an alias space, as its module knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasId {
    /// The id (a folder's).
    pub id: String,
    /// The strong id it names (its Account), when known.
    pub strong: Option<String>,
    /// Its own name in AI Juggler (the folder's).
    pub name: String,
    /// Its record is gone (a removed folder): still an alias, no longer
    /// an entity seen now.
    pub gone: bool,
}

/// What lists an alias space's ids: one read per module, keyed by the
/// registry's alias space name.
type Source = fn(&Storage) -> Vec<AliasId>;

/// The modules that know each alias space's ids.
const SOURCES: &[(&str, Source)] = &[("folder", sign_in_folders)];

/// Every sign-in folder ever kept, with the Account it was last read as.
fn sign_in_folders(storage: &Storage) -> Vec<AliasId> {
    storage
        .subscriptions()
        .folders_ever()
        .unwrap_or_default()
        .into_iter()
        .map(|f| AliasId {
            id: f.id,
            strong: f.account.filter(|a| !a.trim().is_empty()),
            name: f.label,
            gone: f.removed,
        })
        .collect()
}

/// An alias id that is an entity of its own (a folder: a `profile`),
/// with the link to the entity it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasEntity<'a> {
    /// Its entity kind.
    pub kind: &'static str,
    /// Its id.
    pub id: &'a str,
    /// Its name.
    pub name: &'a str,
    /// Its record is gone.
    pub gone: bool,
    /// The link to what it names, that entity's kind and its strong id.
    pub names: Option<(&'static str, &'static str, &'a str)>,
}

/// The aliases known now, and the canonical key each alias-keyed node
/// moves to.
#[derive(Clone, Debug, Default)]
pub struct Identity {
    map: AliasMap,
    ids: Vec<(&'static AliasKind, AliasId)>,
    /// An alias-keyed node's key (as [`stored::entity_key`] built it) →
    /// the canonical key and the alias id.
    moved: BTreeMap<String, (String, String)>,
}

impl Aliases for Identity {
    fn strong_id(&self, kind: &str, id: &str) -> Option<String> {
        self.map.strong_id(kind, id)
    }
}

impl Identity {
    /// The aliases the app's records hold now (see `SOURCES`).
    #[must_use]
    pub fn load(storage: &Storage) -> Self {
        Self::from_ids(pack::alias_kinds().iter().flat_map(|row| {
            SOURCES
                .iter()
                .filter(|(name, _)| *name == row.name)
                .flat_map(move |(_, read)| read(storage).into_iter().map(move |id| (row, id)))
                .collect::<Vec<_>>()
        }))
    }

    /// The aliases of these ids (a test builds its own).
    #[must_use]
    pub fn from_ids(ids: impl IntoIterator<Item = (&'static AliasKind, AliasId)>) -> Self {
        let mut out = Self::default();
        for (row, id) in ids {
            if let Some(strong) = id.strong.as_deref()
                && strong != id.id
                && let Some(prefix) = pack::entity(row.of).map(|k| k.prefix)
            {
                out.map.insert(row.of, &id.id, strong);
                if let Some(canonical) = pack::entity_key(row.of, strong) {
                    out.moved.insert(
                        stored::entity_key(prefix, &id.id),
                        (canonical, id.id.clone()),
                    );
                }
            }
            out.ids.push((row, id));
        }
        out
    }

    /// THE identity function: the canonical key of the entity of `kind`
    /// that `id` names (an alias read as the strong id it stands for).
    /// `None` for a kind that isn't an entity, or an empty id.
    #[must_use]
    pub fn key(&self, kind: &str, id: &str) -> Option<String> {
        pack::entity_key_in(kind, id, self)
    }

    /// The canonical key of a stored node's key: its entity's when the
    /// key is an alias's, itself otherwise.
    #[must_use]
    pub fn canonical_key<'k>(&'k self, key: &'k str) -> &'k str {
        self.moved.get(key).map_or(key, |(to, _)| to.as_str())
    }

    /// The node keys that are aliases, each with its canonical key and
    /// alias id.
    pub fn moved(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.moved
            .iter()
            .map(|(from, (to, id))| (from.as_str(), to.as_str(), id.as_str()))
    }

    /// The words a canonical node is found by for its aliases: each alias
    /// id that names it and the old key built from it (§5).
    #[must_use]
    pub fn aliases_of(&self, canonical: &str) -> Vec<String> {
        self.moved
            .iter()
            .filter(|(_, (to, _))| to == canonical)
            .flat_map(|(from, (_, id))| [id.clone(), from.clone()])
            .collect()
    }

    /// Each alias id that is an entity of its own (a folder is a profile),
    /// with what it names.
    pub fn alias_entities(&self) -> impl Iterator<Item = AliasEntity<'_>> {
        self.ids.iter().filter_map(|(row, id)| {
            let kind = row.is?;
            let names = row
                .link
                .zip(id.strong.as_deref())
                .map(|(link, strong)| (link, row.of, strong));
            Some(AliasEntity {
                kind,
                id: &id.id,
                name: &id.name,
                gone: id.gone,
                names,
            })
        })
    }

    /// The name an alias id gives the entity it names, or the entity it
    /// is (its first one's, a removed folder's too): what a node with no
    /// other source is called.
    #[must_use]
    pub fn alias_name(&self, canonical: &str) -> Option<&str> {
        self.ids
            .iter()
            .filter(|(row, id)| {
                id.strong
                    .as_deref()
                    .and_then(|s| self.key(row.of, s))
                    .is_some_and(|k| k == canonical)
                    || [Some(row.of), row.is]
                        .into_iter()
                        .flatten()
                        .filter_map(pack::entity)
                        .any(|k| stored::entity_key(k.prefix, &id.id) == canonical)
            })
            .map(|(_, id)| id.name.as_str())
            .find(|n| !n.trim().is_empty())
    }

    /// `batch` with every key an alias held made canonical (see the
    /// module); `None` when it holds none.
    #[must_use]
    pub fn canonical(&self, batch: &Batch) -> Option<Batch> {
        if self.moved.is_empty()
            || !batch
                .ops
                .iter()
                .any(|op| keys(op).iter().any(|k| self.moved.contains_key(*k)))
        {
            return None;
        }
        let mut out = Batch::new();
        for op in &batch.ops {
            if let Some(op) = self.op(op) {
                out.op(op);
            }
        }
        Some(out)
    }

    /// One write, canonical (`None`: it became a no-op, a link or merge
    /// of a node to itself).
    fn op(&self, op: &Op) -> Option<Op> {
        let to = |key: &str| self.canonical_key(key).to_owned();
        Some(match op {
            Op::Upsert(node) => Op::Upsert(self.node(node)),
            Op::Link(link) => {
                let (src, dst) = (to(&link.src), to(&link.dst));
                if src == dst {
                    return None;
                }
                Op::Link(gyrus::NewLink {
                    src,
                    dst,
                    ..link.clone()
                })
            }
            Op::Unlink { src, kind, dst } => Op::Unlink {
                src: to(src),
                kind: kind.clone(),
                dst: to(dst),
            },
            Op::Close { key, at } => Op::Close {
                key: to(key),
                at: *at,
            },
            Op::Archive { key } => Op::Archive { key: to(key) },
            Op::Restore { key } => Op::Restore { key: to(key) },
            Op::Settle { key } => Op::Settle { key: to(key) },
            Op::Remove { key } => Op::Remove { key: to(key) },
            Op::Maintain {
                key,
                tier,
                priority,
                salience,
            } => Op::Maintain {
                key: to(key),
                tier: *tier,
                priority: *priority,
                salience: *salience,
            },
            Op::Reinforce {
                key,
                intensity,
                valence,
                at,
            } => Op::Reinforce {
                key: to(key),
                intensity: *intensity,
                valence: *valence,
                at: *at,
            },
            Op::Rate {
                key,
                importance,
                reason,
            } => Op::Rate {
                key: to(key),
                importance: *importance,
                reason: reason.clone(),
            },
            Op::Fold { child, parent } => Op::Fold {
                child: to(child),
                parent: to(parent),
            },
            Op::Merge { from, into } => {
                let (from, into) = (to(from), to(into));
                if from == into {
                    return None;
                }
                Op::Merge { from, into }
            }
        })
    }

    /// A node write moved to its canonical key: the strong id in its
    /// props when that key is hashed, the alias's name dropped (a
    /// folder's name isn't its Account's), its aliases added.
    fn node(&self, node: &gyrus::NewNode) -> gyrus::NewNode {
        let Some((key, _)) = self.moved.get(&node.key) else {
            return node.clone();
        };
        let mut moved = node.clone();
        moved.key.clone_from(key);
        let strong = key.split_once(':').map_or("", |(_, rest)| rest);
        let mut props = node.props.as_object().cloned().unwrap_or_default();
        props.remove(NAME_PROP);
        props.remove(NAME_AS_OF_PROP);
        props.remove("id");
        if strong.starts_with(stored::HASHED)
            && let Some(id) = self.strong_of(key)
        {
            props.insert("id".to_owned(), serde_json::Value::String(id));
        }
        moved.props = serde_json::Value::Object(props);
        for alias in self.aliases_of(key) {
            if !moved.aliases.contains(&alias) {
                moved.aliases.push(alias);
            }
        }
        moved
    }

    /// The strong id a canonical key names (for a hashed key's props).
    fn strong_of(&self, canonical: &str) -> Option<String> {
        self.ids.iter().find_map(|(row, id)| {
            let strong = id.strong.as_deref()?;
            (self.key(row.of, strong).as_deref() == Some(canonical)).then(|| strong.to_owned())
        })
    }
}

/// The keys one write names.
fn keys(op: &Op) -> Vec<&str> {
    match op {
        Op::Upsert(node) => vec![node.key.as_str()],
        Op::Link(link) => vec![link.src.as_str(), link.dst.as_str()],
        Op::Unlink { src, dst, .. } => vec![src.as_str(), dst.as_str()],
        Op::Close { key, .. }
        | Op::Archive { key }
        | Op::Restore { key }
        | Op::Settle { key }
        | Op::Remove { key }
        | Op::Maintain { key, .. }
        | Op::Reinforce { key, .. }
        | Op::Rate { key, .. } => vec![key.as_str()],
        Op::Fold { child, parent } => vec![child.as_str(), parent.as_str()],
        Op::Merge { from, into } => vec![from.as_str(), into.as_str()],
    }
}

/// A key is of a kind that has aliases (the registry's `alias_keys`).
fn aliased(key: &str) -> bool {
    pack::kind_of_key(key).is_some_and(|k| !k.alias_keys.is_empty())
}

/// `batch` made canonical through the aliases `storage` holds now, when
/// any of its keys is of a kind that has aliases (the aliases are read
/// only then); `None` when nothing moves.
#[must_use]
pub fn canonical_for(storage: &Storage, batch: &Batch) -> Option<Batch> {
    if !batch.ops.iter().any(|op| keys(op).into_iter().any(aliased)) {
        return None;
    }
    Identity::load(storage).canonical(batch)
}

#[cfg(test)]
#[path = "identity_tests.rs"]
mod tests;
