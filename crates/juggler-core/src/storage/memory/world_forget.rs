//! Forgetting Bot memory v2's own memories (`bot-memory-v2.md` §10a,
//! 0.5.10): the Events, Patterns, States, Notes, Commitments and
//! Procedures the write path keeps in the world model, by node key, by the
//! entity they are about, by who wrote them, or by the event kinds a
//! module records. Forget's care everywhere ([`MemoryStore::forget`]):
//! one `IMMEDIATE` transaction with `secure_delete` on, every link, alias,
//! vector and keyword entry with its node, the keyword buckets that held
//! them rebuilt, one `memory.forgot` event (counts only), a tombstone per
//! node so a restore of an older backup on this Mac drops it again, then
//! the WAL folded and truncated, then out of the in-memory index.
//!
//! - **Whose:** what the user stated (authority `user`) goes only when the
//!   user forgets it, as with every record.
//! - **What goes with it:** an Event goes with its Pattern (`instance_of`),
//!   and a reflection with what it cites (`derived_from`): it rests on
//!   what was forgotten.
//! - Core can't read the app's registry, so the app names the event kinds
//!   ([`WorldForget::events`]); nothing here keeps a list of kind names.

use rusqlite::Connection;

use super::log::{Actor, NewEvent, Stream, append_in};
use super::secure::{SecureHold, fold_wal};
use super::store::MemoryStore;
use super::types::MemoryError;
use crate::storage::write_transaction;

/// A tombstone's mark for a world node (`memory_forgotten.subject_id` is
/// `gyrus:` and the node's key): a record's tombstone is its random
/// subject id, which never starts so.
pub const WORLD_TOMBSTONE: &str = "gyrus:";

/// What a forget of world memories reaches (any of them).
#[derive(Clone, Copy, Debug, Default)]
pub struct WorldForget<'a> {
    /// These memory nodes, by key (a memory screen row's Forget).
    pub keys: &'a [&'a str],
    /// Every memory about these entities: its subject is one of them, or
    /// a State's object is (forgetting an entity, §10a).
    pub about: &'a [&'a str],
    /// Every memory Bot wrote itself (authority `model`: reflections).
    pub model: bool,
    /// Every Event and Pattern of these event kinds (the app's: what a
    /// module records, as Forget what Bot learned names learning's).
    pub events: &'a [&'a str],
}

/// What a forget of world memories did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldForgotten {
    /// Nodes removed (their links with them).
    pub nodes: usize,
    /// Memories the user stated, kept (the forget wasn't the user's).
    pub kept_stated: usize,
    /// The WAL was folded in and truncated.
    pub wal_folded: bool,
}

/// The nodes `what` names, with their authority.
fn selected(conn: &Connection, what: &WorldForget<'_>) -> rusqlite::Result<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut push = |row: (String, String)| {
        if !out.iter().any(|(k, _)| *k == row.0) {
            out.push(row);
        }
    };
    let row = |r: &rusqlite::Row<'_>| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?));
    for key in what.keys {
        let mut stmt =
            conn.prepare_cached("SELECT key, authority FROM gyrus_nodes WHERE key = ?1")?;
        for found in stmt.query_map([key], row)? {
            push(found?);
        }
    }
    for entity in what.about {
        let mut stmt = conn.prepare_cached(
            "SELECT key, authority FROM gyrus_nodes
             WHERE json_extract(props, '$.subject') = ?1
                OR (json_extract(props, '$.predicate') IS NOT NULL
                    AND json_extract(props, '$.object') = ?1)",
        )?;
        for found in stmt.query_map([entity], row)? {
            push(found?);
        }
    }
    if what.model {
        let mut stmt = conn
            .prepare_cached("SELECT key, authority FROM gyrus_nodes WHERE authority = 'model'")?;
        for found in stmt.query_map([], row)? {
            push(found?);
        }
    }
    for event in what.events {
        let mut stmt = conn.prepare_cached(
            "SELECT key, authority FROM gyrus_nodes WHERE json_extract(props, '$.event') = ?1",
        )?;
        for found in stmt.query_map([event], row)? {
            push(found?);
        }
    }
    Ok(out)
}

/// `keys` with the Events that are instances of them (a Pattern takes its
/// dated occurrences with it).
fn with_instances(conn: &Connection, keys: &mut Vec<String>) -> rusqlite::Result<()> {
    let mut stmt = conn.prepare_cached(
        "SELECT s.key FROM gyrus_links l
         JOIN gyrus_nodes s ON s.id = l.src JOIN gyrus_nodes d ON d.id = l.dst
         WHERE l.kind = 'instance_of' AND d.key = ?1",
    )?;
    let mut found: Vec<String> = Vec::new();
    for key in keys.iter() {
        for event in stmt.query_map([key], |r| r.get::<_, String>(0))? {
            found.push(event?);
        }
    }
    for key in found {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    Ok(())
}

impl MemoryStore<'_> {
    /// Forgets the world memories `what` names (see the module), as
    /// `actor`; then out of `graph`'s index (without it the index finds
    /// itself behind and is rebuilt before its next read).
    ///
    /// # Errors
    ///
    /// Storage failures (nothing is removed unless all of it is).
    pub fn forget_world(
        &self,
        what: &WorldForget<'_>,
        actor: &Actor,
        now_ms: i64,
        graph: Option<&gyrus::Graph>,
    ) -> Result<WorldForgotten, MemoryError> {
        let mut out = WorldForgotten::default();
        if !super::world::installed(self.conn)? {
            return Ok(out);
        }
        let pending = {
            let _hold = SecureHold::on(self.conn)?;
            let tx = write_transaction(self.conn)?;
            let mut keys: Vec<String> = Vec::new();
            for (key, authority) in selected(&tx, what)? {
                if *actor != Actor::User && authority == gyrus::Authority::User.as_str() {
                    out.kept_stated += 1;
                } else {
                    keys.push(key);
                }
            }
            if keys.is_empty() {
                return Ok(out);
            }
            with_instances(&tx, &mut keys)?;
            let keys = super::world::with_derived(&tx, &keys)?;
            for key in &keys {
                tx.execute(
                    "INSERT INTO memory_forgotten (subject_id, forgotten_ms) VALUES (?1, ?2)
                     ON CONFLICT (subject_id) DO UPDATE SET forgotten_ms = excluded.forgotten_ms",
                    rusqlite::params![format!("{WORLD_TOMBSTONE}{key}"), now_ms],
                )?;
            }
            let (pending, erased) = super::world::forget_keys(&tx, &keys)?;
            out.nodes = erased.nodes;
            let mut event = NewEvent::new(now_ms, Stream::Memory, "forgot", actor.clone());
            event.payload = serde_json::json!({ "world_nodes": erased.nodes });
            append_in(&tx, &event, None)?;
            tx.commit()?;
            pending
        };
        out.wal_folded = fold_wal(self.conn)?;
        if let Some(graph) = graph {
            graph.publish(&pending);
        }
        Ok(out)
    }
}
