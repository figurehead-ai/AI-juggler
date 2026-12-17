//! Bot memory v2 §5 (0.5.10): an entity's **name snapshot** on its node,
//! and the reads its identity and lifecycle need.
//!
//! - **A name is kept by every write.** An entity node holds its name as
//!   the records last gave it (`props.name`, with `props.name_as_of`), so
//!   a node whose source is gone still reads as itself, never "A
//!   account". gyrus replaces a node's props on every write, and most
//!   writers (a turn's citations, a memory's entities) don't know the
//!   name: the gate carries the stored snapshot into any write of the node
//!   that holds none (`keep_names`). Only a write that names it changes
//!   it.
//! - **The reads:** the stored entity nodes of some kinds with their props
//!   and lifecycle columns ([`WorldReader::nodes_of`]), and the one-time
//!   clearing of the outcome numbers 0.5.7–0.5.9 folded into entities
//!   ([`MemoryStore::clear_world_outcomes`]).

use rusqlite::{Connection, OptionalExtension as _, params};

use super::store::MemoryStore;
use super::types::MemoryError;
use super::world::WorldReader;

/// The prop that holds an entity's name as the records last gave it.
pub const NAME_PROP: &str = "name";
/// The prop that holds when the records gave that name (epoch ms).
pub const NAME_AS_OF_PROP: &str = "name_as_of";

/// The props a write that doesn't carry them keeps from the stored node.
const KEPT: [&str; 2] = [NAME_PROP, NAME_AS_OF_PROP];

/// `batch` with each node write that holds no name given the stored
/// node's name snapshot (see the module). A node not stored yet, or one
/// with no snapshot, is written as it is.
pub(super) fn keep_names(conn: &Connection, batch: &gyrus::Batch) -> gyrus::Batch {
    let mut out = batch.clone();
    for op in &mut out.ops {
        let gyrus::Op::Upsert(node) = op else {
            continue;
        };
        let Some(props) = node.props.as_object_mut() else {
            continue;
        };
        if props.contains_key(NAME_PROP) {
            continue;
        }
        let Some(stored) = stored_props(conn, &node.key) else {
            continue;
        };
        for key in KEPT {
            if let Some(value) = stored.get(key) {
                props.insert(key.to_owned(), value.clone());
            }
        }
    }
    out
}

/// The stored props of the node keyed `key` (`None`: no such node, or
/// gyrus's tables aren't here).
fn stored_props(
    conn: &Connection,
    key: &str,
) -> Option<serde_json::Map<String, serde_json::Value>> {
    let props: String = conn
        .prepare_cached("SELECT props FROM gyrus_nodes WHERE key = ?1")
        .ok()?
        .query_row([key], |row| row.get(0))
        .optional()
        .ok()
        .flatten()?;
    match serde_json::from_str(&props) {
        Ok(serde_json::Value::Object(map)) => Some(map),
        _ => None,
    }
}

/// A stored entity node as its identity and lifecycle read it.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredEntity {
    /// Its kind.
    pub kind: String,
    /// Its key.
    pub key: String,
    /// Its props (a JSON object).
    pub props: serde_json::Value,
    /// As of (epoch ms).
    pub as_of: i64,
    /// Last used by a context (epoch ms).
    pub last_used: Option<i64>,
    /// Out of walks.
    pub archived: bool,
    /// Valid until (epoch ms): closed when set.
    pub valid_to: Option<i64>,
    /// The outcome strength 0.5.7–0.5.9 folded into it.
    pub intensity: f32,
    /// Its label in the keyword index (0.5.10, AJ-E3886: its name).
    pub label: String,
}

impl StoredEntity {
    /// A string prop.
    #[must_use]
    pub fn prop(&self, name: &str) -> Option<&str> {
        self.props.get(name).and_then(serde_json::Value::as_str)
    }

    /// A number prop (epoch ms).
    #[must_use]
    pub fn time(&self, name: &str) -> Option<i64> {
        self.props.get(name).and_then(serde_json::Value::as_i64)
    }

    /// Its name snapshot.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.prop(NAME_PROP).filter(|n| !n.trim().is_empty())
    }
}

/// An `f64` from SQLite as the `f32` gyrus keeps.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an intensity is 0..=1: f32 holds it"
)]
const fn narrow(value: f64) -> f32 {
    value as f32
}

impl WorldReader<'_> {
    /// The stored nodes of `kinds`, by key (none when gyrus's tables
    /// aren't here).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn nodes_of(&self, kinds: &[&str]) -> Result<Vec<StoredEntity>, MemoryError> {
        if !self.installed() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare_cached(
            "SELECT kind, key, props, as_of, last_used, archived_at IS NOT NULL, valid_to,
                    intensity, label
               FROM gyrus_nodes WHERE kind = ?1 ORDER BY key",
        )?;
        let mut out = Vec::new();
        for kind in kinds {
            let rows = stmt.query_map([kind], |row| {
                let props: String = row.get(2)?;
                Ok(StoredEntity {
                    kind: row.get(0)?,
                    key: row.get(1)?,
                    props: serde_json::from_str(&props).unwrap_or_else(|_| serde_json::json!({})),
                    as_of: row.get(3)?,
                    last_used: row.get(4)?,
                    archived: row.get(5)?,
                    valid_to: row.get(6)?,
                    intensity: narrow(row.get(7)?),
                    label: row.get(8)?,
                })
            })?;
            for row in rows {
                out.push(row?);
            }
        }
        Ok(out)
    }
}

impl MemoryStore<'_> {
    /// Bot memory v2 §12 step 2: the outcome numbers 0.5.7–0.5.9 folded
    /// into entity nodes of `kinds` (intensity and valence) cleared: they
    /// can't be split back into the events they came from. What the user
    /// stated is never touched. The index is told (the write generation
    /// moves on), so the next read rebuilds it. Returns the nodes cleared.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn clear_world_outcomes(&self, kinds: &[&str]) -> Result<usize, MemoryError> {
        if !super::world::installed(self.conn)? {
            return Ok(0);
        }
        let tx = crate::storage::write_transaction(self.conn)?;
        let mut cleared = 0;
        for kind in kinds {
            cleared += tx.execute(
                "UPDATE gyrus_nodes SET intensity = 0, valence = 0
                  WHERE kind = ?1 AND (intensity > 0 OR valence <> 0) AND authority <> 'user'",
                params![kind],
            )?;
        }
        if cleared > 0 {
            tx.execute("UPDATE gyrus_meta SET v = v + 1 WHERE k = 'gen'", [])?;
        }
        tx.commit()?;
        Ok(cleared)
    }
}
