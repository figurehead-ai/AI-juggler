//! Bot's world model on this store (ADR-0038, AJ-E3832): gyrus's tables
//! live in this database (V56), and every write of them passes this
//! store's write gate, in one short hold with its log event, as a memory
//! record's does (ADR-0037 §1.3):
//!
//! 1. **The writer** covers the world model ([`KindWriter::covers_world`]).
//! 2. **The pack** declares every node kind, link kind and its ends; the
//!    bounds hold; an agent's node is untrusted by type (gyrus's checks).
//! 3. **No secrets:** the D-14 pass over every label, alias, property and
//!    provenance; a hit refuses the whole batch.
//! 4. **Authority:** a change never comes from a lower authority than the
//!    node's (gyrus, in the transaction).
//! 5. **Committed, then published:** the change set reaches the in-memory
//!    index only after the commit ([`gyrus::Graph::publish`]).
//!
//! Forget reaches the graph from [`MemoryStore::forget`]: a forgotten
//! subject's `memory` node (keyed by its random subject id, never its
//! words) and the nodes of the Chat turns it redacted go in the same
//! transaction, with `secure_delete` on and the keyword buckets that held
//! them rebuilt; then the WAL is truncated; then the in-memory removal.
//!
//! 0.5.7: **a bad write is refused alone, never its batch**
//! ([`MemoryStore::write_world`]), and an entity's key is made in one
//! place ([`entity_key`]), so an id gyrus can't take as a key (a Claude
//! Desktop app's folder, with its space) is never refused at all.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use rusqlite::Connection;
use sha2::{Digest, Sha256};

use super::log::{Actor, NewEvent, Stream, append_in};
use super::secure::SecureHold;
use super::store::MemoryStore;
use super::types::{KindWriter, MemoryError, Refusal, SecretScan};
use crate::storage::write_transaction;

/// V56 (ADR-0038 §1): gyrus's tables, in this database's migration chain
/// after V55. The batch is gyrus's own frozen `SCHEMA_V1`.
pub const V56: &str = gyrus::SCHEMA_V1;

/// V63 (0.5.7, ADR-0038, 2026-12-07 amendment): the memory score's columns on
/// gyrus's nodes (importance, intensity, valence, the model's reason, when
/// it rated). gyrus's own frozen `SCHEMA_V2`: columns with constant
/// defaults only, so no row is rewritten.
pub const V63: &str = gyrus::SCHEMA_V2;

/// V64 (0.5.7, ADR-0038, 2026-12-07 amendment): a one-off repair of what
/// one development build (commit 37d100491) wrote.
///
/// - **Outcomes.** That build's first upkeep read every old notice as if
///   it had just happened: each outcome node got the outcome's full
///   strength and its `as_of` moved to that moment. Each such node goes
///   back to intensity and valence 0 and its own last known time, and
///   the outcomes' cursor rewinds, so the next pass reads every notice
///   again by when it happened. Tiers stay: Bot's world writes its
///   entities long-term, and that build engrained nothing on top
///   (checked on Dev: 0 engrained).
/// - **Ratings.** Its model step rated from one line per item, without
///   calibration, and rated most projects 10 of 10. Its ratings are
///   cleared, so the next pass rates again with the item's facts.
///
/// Intensity and ratings are set only since that build, so on any other
/// database (every release) no row matches and nothing changes. What the
/// user stated is never touched.
pub const V64: &str = "UPDATE gyrus_nodes
   SET intensity = 0, valence = 0,
       as_of = MAX(created, COALESCE(last_used, created))
 WHERE intensity > 0 AND authority <> 'user';
UPDATE gyrus_nodes SET importance = NULL, matters = '', rated = NULL
 WHERE rated IS NOT NULL AND authority <> 'user';
DELETE FROM app_settings WHERE key = 'world.outcomes_after';";

/// The node key of a memory record's subject (its random id: a key never
/// holds the words).
#[must_use]
pub fn memory_key(subject_id: &str) -> String {
    format!("memory:{subject_id}")
}

/// The node key of a Chat turn (a pointer: the words stay in the turn).
#[must_use]
pub fn turn_key(turn_id: &str) -> String {
    format!("turn:{turn_id}")
}

/// The node key of a Chat topic.
#[must_use]
pub fn topic_key(topic_id: &str) -> String {
    format!("topic:{topic_id}")
}

/// What starts an entity key's hashed id (a plain id never starts with it).
pub const HASHED: &str = "~";

/// The node key of entity `kind` with id `id`: the one encoding every
/// writer and reader uses (0.5.7). An id that is already a code stays as
/// it is (`session:s-1`: every node stored before keeps its key); any other
/// (whitespace in it, too long for gyrus's key, or starting with
/// [`HASHED`]) is the first 128 bits of its SHA-256 (`app:~3f…`), and its
/// node keeps the real id in its props ([`entity_props`]).
#[must_use]
pub fn entity_key(kind: &str, id: &str) -> String {
    let plain = format!("{kind}:{id}");
    if !id.is_empty() && !id.starts_with(HASHED) && gyrus::key_like(&plain) {
        return plain;
    }
    let digest = Sha256::digest(id.as_bytes());
    let mut key = format!("{kind}:{HASHED}");
    for byte in digest.iter().take(16) {
        let _ = write!(key, "{byte:02x}");
    }
    key
}

/// The props an entity node carries: its real id when its key holds a
/// hash, nothing otherwise.
#[must_use]
pub fn entity_props(kind: &str, id: &str) -> serde_json::Value {
    if entity_key(kind, id) == format!("{kind}:{id}") {
        serde_json::json!({})
    } else {
        serde_json::json!({ "id": id })
    }
}

/// `key` is the node key of entity `kind` `id` ([`entity_key`] read back,
/// without hashing a plain key).
#[must_use]
pub fn entity_matches(kind: &str, id: &str, key: &str) -> bool {
    match key.split_once(':') {
        Some((k, rest)) if k == kind => {
            if rest.starts_with(HASHED) {
                entity_key(kind, id) == key
            } else {
                rest == id
            }
        }
        _ => false,
    }
}

/// The node kinds learned from what the user does (ADR-0042 §7.2, 0.5.7):
/// each keyed by its `observed` record's subject id and `derived_from` its
/// `memory` node, so forgetting the record forgets them.
pub const OBSERVED_KINDS: &[&str] = &["preference", "behaviour", "rule"];

/// The key of the node of `kind` (one of [`OBSERVED_KINDS`]) learned with
/// the `observed` record of subject id `subject_id`.
#[must_use]
pub fn observed_key(kind: &str, subject_id: &str) -> String {
    format!("{kind}:{subject_id}")
}

fn gyrus_error(error: gyrus::Error) -> MemoryError {
    match error {
        gyrus::Error::Sqlite(e) => MemoryError::from(e),
        gyrus::Error::Refused(why) => MemoryError::Refused(Refusal::World(why)),
        other => MemoryError::Refused(Refusal::World(match other {
            gyrus::Error::Pack(_) => gyrus::Refusal::UndeclaredKind,
            _ => gyrus::Refusal::Bounds,
        })),
    }
}

/// A world error as SQLite's, for the backup's scrub (which speaks
/// `rusqlite`).
pub(super) fn sqlite(error: MemoryError) -> rusqlite::Error {
    match error {
        MemoryError::Core(crate::error::CoreError::Storage(e)) => e,
        other => rusqlite::Error::ToSqlConversionFailure(Box::new(other)),
    }
}

/// gyrus's tables are in this database (V56).
///
/// # Errors
///
/// Storage failures.
pub fn installed(conn: &Connection) -> Result<bool, MemoryError> {
    gyrus::schema::installed(conn).map_err(gyrus_error)
}

fn log_world_refusal(conn: &Connection, why: Refusal, now_ms: i64) -> Result<(), MemoryError> {
    let mut event = NewEvent::new(now_ms, Stream::Memory, "refused", Actor::App);
    event.payload = serde_json::json!({ "kind": "world", "reason": why.code() });
    append_in(conn, &event, None).map(|_| ())
}

/// The refusals of one write, one event per reason with its count.
fn log_world_refusals(
    conn: &Connection,
    refused: &BTreeMap<&'static str, usize>,
    now_ms: i64,
) -> Result<(), MemoryError> {
    for (code, n) in refused {
        let mut event = NewEvent::new(now_ms, Stream::Memory, "refused", Actor::App);
        event.payload = serde_json::json!({ "kind": "world", "reason": code, "ops": n });
        append_in(conn, &event, None)?;
    }
    Ok(())
}

/// What one world write stored and refused (counts only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldWritten {
    /// Writes stored.
    pub accepted: usize,
    /// Writes refused, each alone.
    pub refused: usize,
}

/// Why one write is refused before the database: the pack, the bounds, a
/// secret in its words.
fn op_refusal(secrets: &dyn SecretScan, pack: &gyrus::Pack, op: &gyrus::Op) -> Option<Refusal> {
    let one = gyrus::Batch {
        ops: vec![op.clone()],
    };
    if let Err(e) = gyrus::store::check(pack, &one) {
        return Some(match e {
            gyrus::Error::Refused(why) => Refusal::World(why),
            _ => Refusal::World(gyrus::Refusal::Bounds),
        });
    }
    one.words()
        .iter()
        .any(|word| secrets.finds_secret(word))
        .then_some(Refusal::Secret)
}

/// The `memory.linked` event of a write (counts only).
fn log_linked(tx: &Connection, pending: &[gyrus::Pending], now_ms: i64) -> Result<(), MemoryError> {
    let sum = |f: fn(&gyrus::Pending) -> usize| pending.iter().map(f).sum::<usize>();
    let mut event = NewEvent::new(now_ms, Stream::Memory, "linked", Actor::App);
    event.payload = serde_json::json!({
        "nodes": sum(|p| p.nodes.len()),
        "links": sum(|p| p.links.len()),
        "unlinked": sum(|p| p.unlinked.len()),
        "removed": sum(|p| p.removed.len()),
    });
    append_in(tx, &event, None).map(|_| ())
}

/// The gate's checks that need no database.
fn gate(
    writer: &KindWriter,
    secrets: &dyn SecretScan,
    pack: &gyrus::Pack,
    batch: &gyrus::Batch,
) -> Result<(), Refusal> {
    if !writer.covers_world() {
        return Err(Refusal::WrongWriter);
    }
    gyrus::store::check(pack, batch).map_err(|e| match e {
        gyrus::Error::Refused(why) => Refusal::World(why),
        _ => Refusal::World(gyrus::Refusal::Bounds),
    })?;
    if batch.words().iter().any(|word| secrets.finds_secret(word)) {
        return Err(Refusal::Secret);
    }
    Ok(())
}

/// Stages `batch` in the caller's transaction after the gate, with its
/// `memory.linked` event (counts only). The caller commits, then publishes.
pub(super) fn stage_in(
    tx: &Connection,
    graph: &gyrus::Graph,
    batch: &gyrus::Batch,
    now_ms: i64,
) -> Result<gyrus::Pending, MemoryError> {
    let batch = &super::world_names::keep_names(tx, batch);
    let pending = gyrus::store::stage(tx, graph.pack(), batch, now_ms).map_err(gyrus_error)?;
    log_linked(tx, std::slice::from_ref(&pending), now_ms)?;
    Ok(pending)
}

/// Forgets the world nodes a forget of these memory subjects reaches, in
/// the caller's transaction: each subject's `memory` node and the nodes of
/// every redacted turn. `None` when gyrus's tables aren't here.
pub(super) fn forget_in(
    tx: &Connection,
    subjects: &[String],
) -> Result<Option<(gyrus::Pending, gyrus::Erased)>, MemoryError> {
    if !installed(tx)? {
        return Ok(None);
    }
    // A world memory's tombstone names its node (Bot memory v2, 0.5.10);
    // a record's, its subject's `memory` node.
    let memory: Vec<String> = subjects
        .iter()
        .map(|s| {
            s.strip_prefix(super::world_forget::WORLD_TOMBSTONE)
                .map_or_else(|| memory_key(s), str::to_owned)
        })
        .collect();
    let mut keys = with_derived(tx, &memory)?;
    let mut stmt = tx.prepare_cached("SELECT id FROM chat_turns WHERE redacted = 1")?;
    let turns = stmt.query_map([], |row| row.get::<_, String>(0))?;
    for turn in turns {
        keys.push(turn_key(&turn?));
    }
    forget_keys(tx, &keys).map(Some)
}

/// `keys` and what was derived from them: a fact a forgotten memory's
/// words became, the preference, behaviour or rule learned with an
/// `observed` record (0.5.7). They carry what the memory held: they go too.
pub(super) fn with_derived(conn: &Connection, keys: &[String]) -> Result<Vec<String>, MemoryError> {
    let mut out = keys.to_vec();
    let mut derived = conn.prepare_cached(
        "SELECT s.key FROM gyrus_links l
         JOIN gyrus_nodes s ON s.id = l.src JOIN gyrus_nodes d ON d.id = l.dst
         WHERE l.kind = 'derived_from' AND d.key = ?1",
    )?;
    for key in keys {
        for found in derived.query_map([key], |row| row.get::<_, String>(0))? {
            out.push(found?);
        }
    }
    Ok(out)
}

/// gyrus's forget of these keys, in the caller's transaction.
pub(super) fn forget_keys(
    tx: &Connection,
    keys: &[String],
) -> Result<(gyrus::Pending, gyrus::Erased), MemoryError> {
    let refs: Vec<&str> = keys.iter().map(String::as_str).collect();
    gyrus::store::forget_in(tx, &refs).map_err(gyrus_error)
}

/// Every node whose key starts with one of `prefixes`, forgotten in the
/// caller's transaction (Clear chat history takes every turn and topic
/// node with the turns). `None` when gyrus's tables aren't here.
pub(super) fn forget_prefixed_in(
    tx: &Connection,
    prefixes: &[&str],
) -> Result<Option<(gyrus::Pending, gyrus::Erased)>, MemoryError> {
    if !installed(tx)? {
        return Ok(None);
    }
    let mut keys: Vec<String> = Vec::new();
    for prefix in prefixes {
        let mut stmt =
            tx.prepare_cached("SELECT key FROM gyrus_nodes WHERE substr(key, 1, length(?1)) = ?1")?;
        for key in stmt.query_map([prefix], |row| row.get::<_, String>(0))? {
            keys.push(key?);
        }
    }
    forget_keys(tx, &keys).map(Some)
}

/// Empties every gyrus table (a copy that holds no memory). No-op without
/// them.
pub(super) fn clear_in(tx: &Connection) -> Result<usize, MemoryError> {
    if !installed(tx)? {
        return Ok(0);
    }
    gyrus::store::clear_in(tx).map_err(gyrus_error)
}

impl MemoryStore<'_> {
    /// Writes nodes and links of Bot's world model through the write gate
    /// (see the module): one `IMMEDIATE` transaction with `secure_delete`
    /// on, its `memory.linked` event in it; then the change set is
    /// published to `graph`'s index.
    ///
    /// 0.5.7: **a bad write is refused alone, never its batch.** Each
    /// write is checked by itself (the pack, the bounds, no secrets); a
    /// refused node takes only the links to and from it. The rest is
    /// staged at once; when the transaction refuses one (a lower
    /// authority, a missing node), each is staged again alone in a
    /// savepoint and only the refused ones are rolled back. Refusals are
    /// logged one event per reason with their count, never the words.
    ///
    /// # Errors
    ///
    /// [`MemoryError::Refused`] when the writer isn't the world model's,
    /// or nothing in the batch could be stored (the first reason); storage
    /// failures (nothing is written then).
    pub fn write_world(
        &self,
        writer: &KindWriter,
        secrets: &dyn SecretScan,
        graph: &gyrus::Graph,
        batch: &gyrus::Batch,
        now_ms: i64,
    ) -> Result<WorldWritten, MemoryError> {
        if !writer.covers_world() {
            let tx = write_transaction(self.conn)?;
            log_world_refusal(&tx, Refusal::WrongWriter, now_ms)?;
            tx.commit()?;
            return Err(MemoryError::Refused(Refusal::WrongWriter));
        }
        // Bot memory v2 §5: a write that doesn't name a node keeps its name.
        let kept = super::world_names::keep_names(self.conn, batch);
        let batch = &kept;
        let pack = graph.pack();
        let mut refused: BTreeMap<&'static str, usize> = BTreeMap::new();
        let mut first: Option<Refusal> = None;
        let mut refuse = |why: Refusal| {
            first.get_or_insert(why);
            *refused.entry(why.code()).or_default() += 1;
        };
        let (kept, bad) = {
            let mut bad: BTreeSet<&str> = BTreeSet::new();
            let mut kept: Vec<gyrus::Op> = Vec::with_capacity(batch.ops.len());
            for op in &batch.ops {
                match op_refusal(secrets, pack, op) {
                    Some(why) => {
                        if let gyrus::Op::Upsert(node) = op {
                            bad.insert(node.key.as_str());
                        }
                        refuse(why);
                    }
                    None => kept.push(op.clone()),
                }
            }
            (kept, bad)
        };
        // A link to or from a refused node goes with it, and only it.
        let mut ops: Vec<gyrus::Op> = Vec::with_capacity(kept.len());
        for op in kept {
            match &op {
                gyrus::Op::Link(link)
                    if bad.contains(link.src.as_str()) || bad.contains(link.dst.as_str()) =>
                {
                    refuse(Refusal::World(gyrus::Refusal::NoSuchNode));
                }
                _ => ops.push(op),
            }
        }
        let mut written = WorldWritten::default();
        let mut pendings: Vec<gyrus::Pending> = Vec::new();
        if !ops.is_empty() {
            let _hold = SecureHold::on(self.conn)?;
            let whole = gyrus::Batch { ops };
            let tx = write_transaction(self.conn)?;
            match gyrus::store::stage(&tx, pack, &whole, now_ms) {
                Ok(pending) => {
                    log_linked(&tx, std::slice::from_ref(&pending), now_ms)?;
                    tx.commit()?;
                    written.accepted = whole.ops.len();
                    pendings.push(pending);
                }
                Err(gyrus::Error::Refused(_)) => {
                    drop(tx);
                    let tx = write_transaction(self.conn)?;
                    for op in whole.ops {
                        tx.execute_batch("SAVEPOINT world_op")?;
                        let one = gyrus::Batch { ops: vec![op] };
                        match gyrus::store::stage(&tx, pack, &one, now_ms) {
                            Ok(pending) => {
                                tx.execute_batch("RELEASE world_op")?;
                                written.accepted += 1;
                                pendings.push(pending);
                            }
                            Err(gyrus::Error::Refused(why)) => {
                                tx.execute_batch("ROLLBACK TO world_op; RELEASE world_op")?;
                                refuse(Refusal::World(why));
                            }
                            Err(other) => return Err(gyrus_error(other)),
                        }
                    }
                    if !pendings.is_empty() {
                        log_linked(&tx, &pendings, now_ms)?;
                    }
                    tx.commit()?;
                }
                Err(other) => return Err(gyrus_error(other)),
            }
        }
        written.refused = refused.values().sum();
        if !refused.is_empty() {
            let tx = write_transaction(self.conn)?;
            log_world_refusals(&tx, &refused, now_ms)?;
            tx.commit()?;
        }
        for pending in &pendings {
            graph.publish(pending);
        }
        match first {
            Some(why) if written.accepted == 0 => Err(MemoryError::Refused(why)),
            _ => Ok(written),
        }
    }

    /// The queued uses of `graph`'s nodes (ADR-0038's `touch`), applied in
    /// this writer hold and published. Counts only: no gate needed beyond
    /// the hold.
    ///
    /// # Errors
    ///
    /// Storage failures (the uses are dropped).
    pub fn flush_world_uses(
        &self,
        graph: &gyrus::Graph,
        now_ms: i64,
    ) -> Result<usize, MemoryError> {
        let uses = graph.take_uses();
        if uses.is_empty() {
            return Ok(0);
        }
        let pending = {
            let _hold = SecureHold::on(self.conn)?;
            let tx = write_transaction(self.conn)?;
            let pending = gyrus::store::touch_in(&tx, &uses, now_ms).map_err(gyrus_error)?;
            tx.commit()?;
            pending
        };
        graph.publish(&pending);
        Ok(uses.len())
    }

    /// 0.5.7 (north star §1, whole-prompt search over the world model):
    /// stores the embeddings of nodes' labels a host made
    /// ([`WorldReader::by_vector`]), in this writer hold. A node gone
    /// since is skipped (forgetting a node drops its vector too). Returns
    /// how many were stored.
    ///
    /// # Errors
    ///
    /// Storage failures (nothing is stored then).
    pub fn put_world_vectors(
        &self,
        vectors: &[(gyrus::NodeId, Vec<f32>)],
    ) -> Result<usize, MemoryError> {
        if vectors.is_empty() {
            return Ok(0);
        }
        let _hold = SecureHold::on(self.conn)?;
        let tx = write_transaction(self.conn)?;
        let mut stored = 0;
        for (id, vector) in vectors {
            if vector.is_empty() || vector.len() > gyrus::types::DIM_MAX {
                continue;
            }
            if gyrus::store::node_by_id(&tx, *id)
                .map_err(gyrus_error)?
                .is_some()
            {
                gyrus::store::put_vector(&tx, *id, vector).map_err(gyrus_error)?;
                stored += 1;
            }
        }
        tx.commit()?;
        Ok(stored)
    }

    /// Forgets, at most `limit` at a time, the `memory` nodes whose record
    /// is gone (removed another way: Clear chat history, the history
    /// bound, a backup's scrub), with forget's own care: `secure_delete`
    /// on, their keyword buckets rebuilt, the WAL folded; then out of
    /// `graph`'s index. Returns how many went.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn forget_dangling_world(
        &self,
        graph: &gyrus::Graph,
        limit: usize,
    ) -> Result<usize, MemoryError> {
        if !installed(self.conn)? {
            return Ok(0);
        }
        let keys: Vec<String> = self
            .conn
            .prepare_cached(
                "SELECT n.key FROM gyrus_nodes n
                 WHERE n.kind = 'memory' AND NOT EXISTS (
                     SELECT 1 FROM memory_records r
                     WHERE 'memory:' || r.subject_id = n.key)
                 LIMIT ?1",
            )?
            .query_map([i64::try_from(limit).unwrap_or(i64::MAX)], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        if keys.is_empty() {
            return Ok(0);
        }
        let pending = {
            let _hold = SecureHold::on(self.conn)?;
            let tx = write_transaction(self.conn)?;
            // 0.5.7: what was learned with the gone record goes with it.
            let all = with_derived(&tx, &keys)?;
            let (pending, _) = forget_keys(&tx, &all)?;
            tx.commit()?;
            pending
        };
        super::secure::fold_wal(self.conn)?;
        graph.publish(&pending);
        Ok(keys.len())
    }

    /// The current version of the subject with this random id (a
    /// `memory` node names its record by it).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn current_by_subject(
        &self,
        subject_id: &str,
    ) -> Result<Option<super::store::Record>, MemoryError> {
        use rusqlite::OptionalExtension;
        Ok(self
            .conn
            .query_row(
                &format!(
                    "SELECT {} FROM memory_records
                     WHERE subject_id = ?1 AND superseded_by IS NULL",
                    super::store::RECORD_COLUMNS
                ),
                [subject_id],
                super::store::record_row,
            )
            .optional()?)
    }

    /// The current, trusted versions after the cursor `after` (their
    /// `seq`), oldest first, at most `limit`, with their cursor: the
    /// world model's one-time linking pass reads every record by pages.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn current_page(
        &self,
        after: i64,
        limit: u32,
    ) -> Result<Vec<(i64, super::store::Record)>, MemoryError> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {}, seq FROM memory_records
             WHERE superseded_by IS NULL AND untrusted = 0 AND seq > ?1
             ORDER BY seq LIMIT ?2",
            super::store::RECORD_COLUMNS
        ))?;
        let rows = stmt
            .query_map(rusqlite::params![after, limit], |row| {
                // The record's columns come first, `seq` after them.
                Ok((row.get::<_, i64>(24)?, super::store::record_row(row)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The gate's checks for a batch, without writing (a record's own
    /// write runs them before its transaction).
    pub(super) fn world_gate(
        writer: &KindWriter,
        secrets: &dyn SecretScan,
        graph: &gyrus::Graph,
        batch: &gyrus::Batch,
    ) -> Result<(), Refusal> {
        gate(writer, secrets, graph.pack(), batch)
    }
}

/// Reads of Bot's world model on this database: the index's build and its
/// generation check, counts and labels. Writes go only through
/// [`MemoryStore::write_world`] (the gate).
#[derive(Debug)]
pub struct WorldReader<'c> {
    pub(super) conn: &'c Connection,
}

impl<'c> WorldReader<'c> {
    /// The reader on `conn`.
    #[must_use]
    pub const fn new(conn: &'c Connection) -> Self {
        Self { conn }
    }

    /// gyrus's tables are here.
    #[must_use]
    pub fn installed(&self) -> bool {
        installed(self.conn).unwrap_or(false)
    }

    /// Builds `graph`'s index from SQLite (one read transaction).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn build(&self, graph: &gyrus::Graph) -> Result<gyrus::Built, MemoryError> {
        graph.build(self.conn).map_err(gyrus_error)
    }

    /// Rebuilds `graph`'s index when it is missing or behind SQLite;
    /// `true` when it rebuilt.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn ensure(&self, graph: &gyrus::Graph) -> Result<bool, MemoryError> {
        graph.ensure(self.conn).map_err(gyrus_error)
    }

    /// `graph`'s index is current with SQLite.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn check(&self, graph: &gyrus::Graph) -> Result<bool, MemoryError> {
        graph.check(self.conn).map_err(gyrus_error)
    }

    /// How many nodes are stored.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn nodes(&self) -> Result<i64, MemoryError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM gyrus_nodes", [], |row| row.get(0))?)
    }

    /// The starting nodes for a question ([`gyrus::ops::seed`]: the host's
    /// matches and exact aliases, then keyword search).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn seed(
        &self,
        snap: &gyrus::Snapshot,
        pack: &gyrus::Pack,
        query: &gyrus::ops::SeedQuery<'_>,
    ) -> Result<Vec<gyrus::ops::Seed>, MemoryError> {
        gyrus::ops::seed(self.conn, snap, pack, query).map_err(gyrus_error)
    }

    /// One bounded batch of the idle pass ([`gyrus::dream::plan`]); the
    /// caller writes it through [`MemoryStore::write_world`].
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn dream(
        &self,
        snap: &gyrus::Snapshot,
        pack: &gyrus::Pack,
        opts: &gyrus::dream::DreamOpts,
    ) -> Result<gyrus::dream::Dreamed, MemoryError> {
        gyrus::dream::plan(self.conn, snap, pack, opts).map_err(gyrus_error)
    }

    /// Up to `limit` live nodes of `kinds` with or without a vector,
    /// newest first, with their keys, `skip` left out
    /// ([`gyrus::store::by_vector`]).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn by_vector(
        &self,
        kinds: &[&str],
        limit: usize,
        skip: &std::collections::HashSet<gyrus::NodeId>,
        which: gyrus::store::Vectored,
    ) -> Result<Vec<(gyrus::NodeId, String)>, MemoryError> {
        gyrus::store::by_vector(self.conn, kinds, limit, skip, which).map_err(gyrus_error)
    }

    /// One node as stored, by key (its props: an event's or pattern's
    /// counts and dates, Bot memory v2 §7).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn node(&self, key: &str) -> Result<Option<gyrus::NodeRow>, MemoryError> {
        gyrus::store::node_by_key(self.conn, key).map_err(gyrus_error)
    }

    /// Up to `limit` nodes of `kind` after the id `after`, in id order
    /// (dreaming's pass over one kind, a page at a time).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn of_kind(
        &self,
        kind: &str,
        after: gyrus::NodeId,
        limit: usize,
    ) -> Result<Vec<gyrus::NodeRow>, MemoryError> {
        gyrus::store::nodes_of_kind(self.conn, kind, after, limit).map_err(gyrus_error)
    }

    /// Up to `limit` nodes of `kind` with a `link` to the node `key`, the
    /// latest first (the patterns about an entity).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn linked_to(
        &self,
        key: &str,
        link: &str,
        kind: &str,
        limit: usize,
    ) -> Result<Vec<gyrus::NodeRow>, MemoryError> {
        gyrus::store::linked_to(self.conn, key, link, kind, limit).map_err(gyrus_error)
    }

    /// Up to `limit` nodes of `kind` last stated in `from..=to` (epoch
    /// ms), the latest first: the events of a briefing's window (Bot
    /// memory v2 §10a).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn between(
        &self,
        kind: &str,
        window: (i64, i64),
        limit: usize,
    ) -> Result<Vec<gyrus::NodeRow>, MemoryError> {
        gyrus::store::nodes_of_kind_between(self.conn, kind, window, limit).map_err(gyrus_error)
    }

    /// The current nodes of `kind` ranked by an integer prop in SQLite,
    /// ties at the cut kept whole ([`gyrus::store::nodes_of_kind_ranked`]):
    /// a Pattern's strongest by count over every one, never the latest N.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn ranked(
        &self,
        kind: &str,
        ranked: gyrus::store::Ranked<'_>,
    ) -> Result<Vec<gyrus::NodeRow>, MemoryError> {
        gyrus::store::nodes_of_kind_ranked(self.conn, kind, ranked).map_err(gyrus_error)
    }

    /// How many current nodes of `kind` there are (counted by SQLite:
    /// about's memory lines, §13.9).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn count(&self, kind: &str) -> Result<u64, MemoryError> {
        gyrus::store::count_of_kind(self.conn, kind).map_err(gyrus_error)
    }

    /// The labels of these nodes (the few a context shows).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn labels(
        &self,
        ids: &[gyrus::NodeId],
    ) -> Result<std::collections::HashMap<gyrus::NodeId, String>, MemoryError> {
        gyrus::store::labels(self.conn, ids).map_err(gyrus_error)
    }
}
