//! The Bot memory screen's reads (0.5.6; Bot memory v2 §9, 0.5.10): the
//! memories Bot keeps, a page at a time, grouped by what they are about;
//! the subjects they are about; the turns a memory was used in; the
//! upkeep passes ("dreaming") with what each moved.
//!
//! **Kinds are data.** This crate can't read the app's registry, so the
//! app passes it in ([`Listing`]): which node kinds (and which record
//! kinds of a record-backed node) are rows and of which sort, how many
//! occurrences a pattern of each event kind needs before it is shown,
//! and each event's and predicate's sentence (what search reads). The
//! SQL reads those as JSON parameters (`json_each`): no kind name is
//! spelled here.
//!
//! Every read is bounded: a page is at most [`PAGE_MAX`] rows by a keyset
//! cursor, never the whole table; counts are one grouped `COUNT(*)`.
//! Nothing here writes.
//!
//! **What is not stored** (so not shown as if it were): when a node moved
//! between tiers (the idle pass sets `tier` in place, with no time). What
//! a pass put away is found by the node's own `archived_at`, which only
//! the idle pass sets: a node put away between the pass before and this
//! one was put away by this one.

use rusqlite::{Connection, OptionalExtension, named_params, params};

use super::types::MemoryError;

/// The most rows one read returns.
pub const PAGE_MAX: u32 = 100;

/// One node kind the screen lists (the registry's, passed in).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ListedKind {
    /// The node kind.
    pub kind: String,
    /// For a node that points at an ADR-0037 record: the record kind this
    /// entry lists (`None`: every node of the kind).
    pub record: Option<String>,
    /// The sort its rows are (`pattern`, `state`, `note`…).
    pub sort: String,
    /// Its words are its own label: a node of it with none isn't a row.
    pub label: bool,
}

/// What the screen lists, from the registry (Bot memory v2 §4, §9).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listing {
    listed: String,
    mins: String,
    says: String,
    you: String,
    reflection: String,
}

impl Listing {
    /// `kinds`: the rows; `mins`: (event kind, occurrences before its
    /// pattern is a row); `says`: (event kind or predicate, its sentence:
    /// search reads it); `you`: the subject of a memory with none of its
    /// own (the user's key); `reflection`: the sort code of a memory the
    /// model wrote.
    #[must_use]
    pub fn new(
        kinds: &[ListedKind],
        mins: &[(&str, u32)],
        says: &[(&str, &str)],
        you: &str,
        reflection: &str,
    ) -> Self {
        let json = |v: serde_json::Value| v.to_string();
        Self {
            listed: json(serde_json::json!(kinds)),
            mins: json(serde_json::json!(mins)),
            says: json(serde_json::json!(
                says.iter()
                    .map(|(name, sentence)| (*name, sentence.to_lowercase()))
                    .collect::<Vec<_>>()
            )),
            you: you.to_owned(),
            reflection: reflection.to_owned(),
        }
    }
}

/// The listed rows, as a common table: every node a [`Listing`] names
/// that is the app's or the user's words (never another agent's), still
/// current (not closed), not learned structure of an observed record,
/// about something with a name (its name snapshot, or the user: never "A
/// account") and (a pattern) seen as often as its event kind asks; with
/// its subject, its sort and its rank.
const ROWS_SQL: &str = "WITH l AS (
    SELECT json_extract(value, '$.kind') AS kind, json_extract(value, '$.record') AS record,
           json_extract(value, '$.sort') AS sort, json_extract(value, '$.label') AS label
    FROM json_each(:listed)
), items AS (
    SELECT n.id, n.key, n.kind, json_extract(n.props, '$.record') AS record, n.label,
           n.untrusted, n.tier, n.priority, n.authority, n.as_of, n.last_used, n.use_count,
           n.archived_at, n.created, n.importance, n.matters, n.rated, n.props,
           COALESCE(json_extract(n.props, '$.subject'), :you) AS subject,
           CASE WHEN n.authority = 'model' THEN :reflection ELSE l.sort END AS sort,
           MAX(COALESCE(n.last_used, n.as_of), n.as_of) AS rnk
    FROM gyrus_nodes n JOIN l ON l.kind = n.kind
         AND (l.record IS NULL OR l.record = json_extract(n.props, '$.record'))
    WHERE n.untrusted = 0 AND n.valid_to IS NULL AND (l.label = 0 OR n.label <> '')
      AND COALESCE(json_extract(n.props, '$.of'), '') <> 'observed'
      AND (json_extract(n.props, '$.subject') IS NULL OR EXISTS (
          SELECT 1 FROM gyrus_nodes s WHERE s.key = json_extract(n.props, '$.subject')
            AND (s.key = :you OR COALESCE(json_extract(s.props, '$.name'), '') <> '')))
      AND COALESCE(json_extract(n.props, '$.count'), 1) >= COALESCE((
          SELECT json_extract(m.value, '$[1]') FROM json_each(:mins) m
          WHERE json_extract(m.value, '$[0]') = json_extract(n.props, '$.event')), 0)
)";

/// The words a row is found by (lower case): its label, its record's
/// words, its subject's name and kind, its event's or predicate's
/// sentence, its object.
const HAY_SQL: &str = "lower(items.label || ' '
    || COALESCE((SELECT r.text FROM memory_records r
        WHERE items.record IS NOT NULL AND r.untrusted = 0 AND r.superseded_by IS NULL
          AND r.subject_id = substr(items.key, instr(items.key, ':') + 1) LIMIT 1), '') || ' '
    || COALESCE((SELECT json_extract(s.props, '$.name') FROM gyrus_nodes s
        WHERE s.key = items.subject), '') || ' '
    || substr(items.subject, 1, instr(items.subject, ':') - 1) || ' '
    || COALESCE((SELECT json_extract(t.value, '$[1]') FROM json_each(:says) t
        WHERE json_extract(t.value, '$[0]') = COALESCE(json_extract(items.props, '$.event'),
            json_extract(items.props, '$.predicate'))), '') || ' '
    || COALESCE(json_extract(items.props, '$.object'), ''))";

/// The filter's predicate over `rows` (static text; its values are the
/// named parameters `:tier_*`, `:sort`, `:subject`, `:terms`).
const FILTER_SQL: &str = "(CASE :tier
        WHEN 'away' THEN items.archived_at IS NOT NULL
        WHEN 'all' THEN items.archived_at IS NULL
        ELSE items.archived_at IS NULL AND items.tier = :tier END)
    AND (:sort IS NULL OR items.sort = :sort)
    AND (:subject IS NULL OR items.subject = :subject)
    AND (:terms IS NULL OR NOT EXISTS (
        SELECT 1 FROM json_each(:terms) w WHERE instr(HAY, w.value) = 0))";

/// A tier as the screen filters by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenTier {
    /// New, not yet reused.
    Short,
    /// Reused.
    Mid,
    /// Kept until forgotten.
    Long,
    /// Put away by the idle pass (kept, out of every walk).
    Away,
}

impl ScreenTier {
    /// From the code the screen sends.
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        Some(match code {
            "short" => Self::Short,
            "mid" => Self::Mid,
            "long" => Self::Long,
            "away" => Self::Away,
            _ => return None,
        })
    }

    /// Its code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Short => "short",
            Self::Mid => "mid",
            Self::Long => "long",
            Self::Away => "away",
        }
    }
}

/// Which rows a page holds.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScreenFilter<'a> {
    /// One tier (not put away), or what was put away; every tier not put
    /// away when `None`.
    pub tier: Option<ScreenTier>,
    /// One sort's code (or the reflection code), or all.
    pub sort: Option<&'a str>,
    /// One subject's entity key, or all.
    pub subject: Option<&'a str>,
    /// Words each found row holds, all of them (case-insensitive).
    pub words: Option<&'a str>,
}

impl ScreenFilter<'_> {
    fn terms(&self) -> Option<String> {
        let terms: Vec<String> = self
            .words?
            .split_whitespace()
            .map(str::to_lowercase)
            .collect();
        (!terms.is_empty()).then(|| serde_json::json!(terms).to_string())
    }

    fn tier(&self) -> &'static str {
        self.tier.map_or("all", ScreenTier::as_str)
    }
}

/// One item as stored.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemRow {
    /// The node's id.
    pub id: i64,
    /// Its key (`pattern:…`, `memory:<subject>`, …).
    pub key: String,
    /// Its kind.
    pub kind: String,
    /// A record-backed node's record kind.
    pub record: Option<String>,
    /// Its own label (empty for a pointer).
    pub label: String,
    /// The label is another agent's words.
    pub untrusted: bool,
    /// `short`, `mid` or `long`.
    pub tier: String,
    /// 0 low … 3 pinned.
    pub priority: i64,
    /// `user`, `app`, `model` or `agent`.
    pub authority: String,
    /// When it was said or seen.
    pub as_of: i64,
    /// When Bot last used it.
    pub last_used: Option<i64>,
    /// How often Bot used it.
    pub use_count: i64,
    /// When the idle pass put it away.
    pub archived_at: Option<i64>,
    /// When the node was made.
    pub created: i64,
    /// 0.5.7, the memory score: how much it matters (0..=1), when set.
    pub importance: Option<f64>,
    /// The model's reason for its rating, a few words (may be empty).
    pub matters: String,
    /// When the model rated it, if it has.
    pub rated: Option<i64>,
    /// Its stored values (a pattern's counts and dates, a state's
    /// predicate and object).
    pub props: serde_json::Value,
    /// The entity key it is about (a listed row's; `None` read alone).
    pub subject: Option<String>,
    /// Its sort's code, or the reflection code (a listed row's).
    pub sort: Option<String>,
}

impl ItemRow {
    /// The time the list sorts by within a subject: its last use, else
    /// when it was said.
    #[must_use]
    pub fn rank(&self) -> i64 {
        self.last_used.unwrap_or(self.as_of).max(self.as_of)
    }
}

const ITEM_COLUMNS: &str = "id, key, kind, record, label, untrusted, tier, priority, authority, \
     as_of, last_used, use_count, archived_at, created, importance, matters, rated, props, \
     subject, sort";

const NODE_COLUMNS: &str = "id, key, kind, json_extract(props, '$.record'), label, untrusted, \
     tier, priority, authority, as_of, last_used, use_count, archived_at, created, \
     importance, matters, rated, props, NULL, NULL";

fn item_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ItemRow> {
    let props: String = row.get(17)?;
    Ok(ItemRow {
        id: row.get(0)?,
        key: row.get(1)?,
        kind: row.get(2)?,
        record: row.get(3)?,
        label: row.get(4)?,
        untrusted: row.get(5)?,
        tier: row.get(6)?,
        priority: row.get(7)?,
        authority: row.get(8)?,
        as_of: row.get(9)?,
        last_used: row.get(10)?,
        use_count: row.get(11)?,
        archived_at: row.get(12)?,
        created: row.get(13)?,
        importance: row.get(14)?,
        matters: row.get(15)?,
        rated: row.get(16)?,
        props: serde_json::from_str(&props).unwrap_or(serde_json::Value::Null),
        subject: row.get(18)?,
        sort: row.get(19)?,
    })
}

/// How many rows each tile and filter holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScreenCounts {
    /// New, not yet reused (not put away).
    pub short: u64,
    /// Reused.
    pub mid: u64,
    /// Kept until forgotten.
    pub long: u64,
    /// Put away by the idle pass (out of every walk, kept).
    pub away: u64,
    /// Rows not put away, per sort code (the reflection code too).
    pub sorts: Vec<(String, u64)>,
}

impl ScreenCounts {
    /// The rows of one sort code, not put away.
    #[must_use]
    pub fn sort(&self, code: &str) -> u64 {
        self.sorts
            .iter()
            .find(|(c, _)| c == code)
            .map_or(0, |(_, n)| *n)
    }
}

/// A subject and how many rows are about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubjectRow {
    /// Its entity key.
    pub key: String,
    /// Its rows under the filter.
    pub rows: u64,
}

/// An entity as stored: what a row's chip and sentence name it by.
#[derive(Clone, Debug, PartialEq)]
pub struct EntityRow {
    /// Its key.
    pub key: String,
    /// Its kind.
    pub kind: String,
    /// Its props (`name`, `name_as_of`, `id`, lifecycle marks).
    pub props: serde_json::Value,
    /// Closed (retired): its source is gone.
    pub closed: bool,
}

/// A turn a memory came from or was used in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedIn {
    /// The turn's id.
    pub turn: String,
    /// When it was asked.
    pub at_ms: i64,
    /// The question (empty once forgotten).
    pub question: String,
}

/// One upkeep pass, as its log events hold it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    /// The event's sequence number (the page's cursor).
    pub seq: i64,
    /// When it ended.
    pub at_ms: i64,
    /// When the pass before it ended (what it put away is after this).
    pub after_ms: Option<i64>,
    /// Its counts and moves (`world`: promoted, decayed, archived, folded,
    /// merged, rolled up, shaped, reflections, moved…).
    pub payload: serde_json::Value,
    /// Its reflections, when it asked for any (`memory.reflected`, logged
    /// right after it: kept keys, dropped, failed).
    pub reflected: Option<serde_json::Value>,
}

/// A pass changed something: the sum of its event's change counts, the
/// items it moved, or a reflection it kept (the salience rewrites alone
/// don't count: nothing the screen shows moved).
const CHANGED_SQL: &str = "(COALESCE(json_extract(e.payload, '$.world.promoted'), 0)
    + COALESCE(json_extract(e.payload, '$.world.decayed'), 0)
    + COALESCE(json_extract(e.payload, '$.world.archived'), 0)
    + COALESCE(json_extract(e.payload, '$.world.folded'), 0)
    + COALESCE(json_extract(e.payload, '$.world.proposed'), 0)
    + COALESCE(json_extract(e.payload, '$.world.merged'), 0)
    + COALESCE(json_extract(e.payload, '$.world.pruned'), 0)
    + COALESCE(json_extract(e.payload, '$.world.rolled_up'), 0)
    + COALESCE(json_extract(e.payload, '$.world.shaped'), 0)
    + COALESCE(json_extract(e.payload, '$.world.reflections.promoted'), 0)
    + COALESCE(json_extract(e.payload, '$.world.reflections.contradicted'), 0)
    + COALESCE(json_extract(e.payload, '$.world.reflections.retired'), 0)
    + COALESCE(json_array_length(e.payload, '$.world.moved'), 0)
    + COALESCE(json_array_length(REFLECTED, '$.kept'), 0)) > 0";

/// The `memory.reflected` event of pass `e`: the first after it, before
/// the next pass.
const REFLECTED_SQL: &str = "(SELECT r.payload FROM ai_log r
    WHERE r.stream = 'memory' AND r.verb = 'reflected' AND r.seq > e.seq
      AND r.seq < COALESCE((SELECT MIN(x.seq) FROM ai_log x WHERE x.stream = 'memory'
          AND x.verb = 'maintained' AND x.seq > e.seq), 9223372036854775807)
    ORDER BY r.seq LIMIT 1)";

fn changed_sql() -> String {
    CHANGED_SQL.replace("REFLECTED", REFLECTED_SQL)
}

fn n64(v: i64) -> u64 {
    u64::try_from(v).unwrap_or(0)
}

/// The screen's reads over one connection.
#[derive(Debug)]
pub struct MemoryScreen<'c> {
    conn: &'c Connection,
}

impl<'c> MemoryScreen<'c> {
    /// The reads on `conn` (V54's and V56's tables must be there).
    #[must_use]
    pub const fn new(conn: &'c Connection) -> Self {
        Self { conn }
    }

    /// The listed rows' reads, by `listing` (the registry's).
    #[must_use]
    pub const fn listed<'l>(&self, listing: &'l Listing) -> Listed<'c, 'l> {
        Listed {
            conn: self.conn,
            listing,
        }
    }

    /// 0.5.7: how many nodes of each of `kinds` (the entity kinds, the
    /// app's registry) the world model holds, the ones the upkeep put away
    /// left out; kinds with none are absent. Bot says these when asked
    /// what it knows ("my map of your work holds 8 of your 13 accounts").
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn record_nodes(&self, kinds: &[&str]) -> Result<Vec<(String, u64)>, MemoryError> {
        let mut stmt = self.conn.prepare(
            "SELECT kind, COUNT(*) FROM gyrus_nodes
             WHERE archived_at IS NULL AND kind IN (SELECT value FROM json_each(?1))
             GROUP BY kind ORDER BY kind",
        )?;
        let rows = stmt.query_map([serde_json::json!(kinds).to_string()], |row| {
            Ok((row.get::<_, String>(0)?, n64(row.get(1)?)))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// How many nodes of `kinds` there are, the put away left out.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn count_kinds(&self, kinds: &[&str]) -> Result<u64, MemoryError> {
        self.count_of(
            "SELECT COUNT(*) FROM gyrus_nodes
             WHERE archived_at IS NULL AND kind IN (SELECT value FROM json_each(?1))",
            kinds,
        )
    }

    /// `sql`'s one count, `kinds` as its JSON list `?1`.
    fn count_of(&self, sql: &str, kinds: &[&str]) -> Result<u64, MemoryError> {
        let n: i64 = self
            .conn
            .query_row(sql, [serde_json::json!(kinds).to_string()], |row| {
                row.get(0)
            })?;
        Ok(n64(n))
    }

    /// How many current records of `kinds` (ADR-0037 kinds) there are,
    /// another agent's words left out (what Forget everything forgets).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn current_records(&self, kinds: &[&str]) -> Result<u64, MemoryError> {
        self.count_of(
            "SELECT COUNT(*) FROM memory_records
             WHERE superseded_by IS NULL AND untrusted = 0
               AND kind IN (SELECT value FROM json_each(?1))",
            kinds,
        )
    }

    /// One node by its key, as stored (not as a row: no subject, no sort).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn item(&self, key: &str) -> Result<Option<ItemRow>, MemoryError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {NODE_COLUMNS} FROM gyrus_nodes WHERE key = ?1"),
                [key],
                item_row,
            )
            .optional()?)
    }

    /// The nodes of these keys, as stored (the map's names, in one read).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn items(&self, keys: &[&str]) -> Result<Vec<ItemRow>, MemoryError> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {NODE_COLUMNS} FROM gyrus_nodes
             WHERE key IN (SELECT value FROM json_each(?1))"
        ))?;
        let rows = stmt
            .query_map([serde_json::json!(keys).to_string()], item_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The nodes of these ids, as stored (an upkeep log names a node whose
    /// key isn't a code by its id).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn items_by_id(&self, ids: &[i64]) -> Result<Vec<ItemRow>, MemoryError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {NODE_COLUMNS} FROM gyrus_nodes
             WHERE id IN (SELECT value FROM json_each(?1))"
        ))?;
        let rows = stmt
            .query_map([serde_json::json!(ids).to_string()], item_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The entities of these keys as stored: their name snapshots, read
    /// in one go for a page's sentences and chips (no live read).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn entities(&self, keys: &[&str]) -> Result<Vec<EntityRow>, MemoryError> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare_cached(
            "SELECT key, kind, props, valid_to IS NOT NULL FROM gyrus_nodes
             WHERE key IN (SELECT value FROM json_each(?1))",
        )?;
        let rows = stmt
            .query_map([serde_json::json!(keys).to_string()], |row| {
                let props: String = row.get(2)?;
                Ok(EntityRow {
                    key: row.get(0)?,
                    kind: row.get(1)?,
                    props: serde_json::from_str(&props).unwrap_or(serde_json::Value::Null),
                    closed: row.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// For each of these nodes, the nodes its current `links` (link kinds)
    /// point at: (the node's key, the target's key), at most `per` each,
    /// strongest first.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn linked_from(
        &self,
        keys: &[&str],
        links: &[&str],
        per: u32,
    ) -> Result<Vec<(String, String)>, MemoryError> {
        if keys.is_empty() || links.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare_cached(
            "SELECT src_key, dst_key FROM (
                SELECT s.key AS src_key, d.key AS dst_key,
                       ROW_NUMBER() OVER (PARTITION BY s.id ORDER BY l.weight DESC, l.id) AS k
                FROM gyrus_links l
                JOIN gyrus_nodes s ON s.id = l.src
                JOIN gyrus_nodes d ON d.id = l.dst
                WHERE s.key IN (SELECT value FROM json_each(?1))
                  AND l.kind IN (SELECT value FROM json_each(?2))
                  AND l.valid_to IS NULL)
             WHERE k <= ?3",
        )?;
        let rows = stmt
            .query_map(
                params![
                    serde_json::json!(keys).to_string(),
                    serde_json::json!(links).to_string(),
                    per.clamp(1, PAGE_MAX)
                ],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The turns the memory subject was used in, newest first, at most
    /// `limit`, leaving out the turn it came from; with how many there are.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn used_in(
        &self,
        subject_id: &str,
        source_turn: Option<&str>,
        limit: u32,
    ) -> Result<(Vec<UsedIn>, u64), MemoryError> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT t.id, t.at_ms, CASE WHEN t.redacted THEN '' ELSE t.question END
             FROM chat_turn_memory m JOIN chat_turns t ON t.id = m.turn_id
             WHERE m.subject_id = ?1 AND (?2 IS NULL OR t.id != ?2)
             ORDER BY t.at_ms DESC, t.id DESC LIMIT ?3",
        )?;
        let rows = stmt
            .query_map(
                params![subject_id, source_turn, limit.clamp(1, PAGE_MAX)],
                |row| {
                    Ok(UsedIn {
                        turn: row.get(0)?,
                        at_ms: row.get(1)?,
                        question: row.get(2)?,
                    })
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM chat_turn_memory WHERE subject_id = ?1
             AND (?2 IS NULL OR turn_id != ?2)",
            params![subject_id, source_turn],
            |row| row.get(0),
        )?;
        Ok((rows, n64(n)))
    }

    /// One page of upkeep passes, newest first, before the pass `before`
    /// (its `seq`); only those that changed something when `changes`.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn passes(
        &self,
        before: Option<i64>,
        changes: bool,
        limit: u32,
    ) -> Result<Vec<Pass>, MemoryError> {
        let sql = format!(
            "SELECT e.seq, e.at_ms, e.payload,
                (SELECT p.at_ms FROM ai_log p WHERE p.stream = 'memory'
                 AND p.verb = 'maintained' AND p.seq < e.seq ORDER BY p.seq DESC LIMIT 1),
                {REFLECTED_SQL}
             FROM ai_log e
             WHERE e.stream = 'memory' AND e.verb = 'maintained'
               AND (?1 IS NULL OR e.seq < ?1) AND (?2 = 0 OR {changed})
             ORDER BY e.seq DESC LIMIT ?3",
            changed = changed_sql()
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let json = |text: Option<String>| text.and_then(|t| serde_json::from_str(&t).ok());
        let rows = stmt
            .query_map(params![before, changes, limit.clamp(1, PAGE_MAX)], |row| {
                Ok(Pass {
                    seq: row.get(0)?,
                    at_ms: row.get(1)?,
                    payload: json(row.get(2)?).unwrap_or(serde_json::Value::Null),
                    after_ms: row.get(3)?,
                    reflected: json(row.get(4)?),
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// How many passes there are (that changed something, when `changes`).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn pass_count(&self, changes: bool) -> Result<u64, MemoryError> {
        let n: i64 = self.conn.query_row(
            &format!(
                "SELECT COUNT(*) FROM ai_log e WHERE e.stream = 'memory' AND e.verb = 'maintained'
                 AND (?1 = 0 OR {})",
                changed_sql()
            ),
            params![changes],
            |row| row.get(0),
        )?;
        Ok(n64(n))
    }
}

/// The listed rows' reads (the registry's rows, as the screen lists them).
#[derive(Debug)]
pub struct Listed<'c, 'l> {
    conn: &'c Connection,
    listing: &'l Listing,
}

fn filter_sql() -> String {
    FILTER_SQL.replace("HAY", HAY_SQL)
}

/// A filter's named parameters with the listing's (`subject`: the
/// filter's, or none for the subjects' own reads).
struct Bound<'a> {
    listing: &'a Listing,
    tier: &'static str,
    sort: Option<&'a str>,
    subject: Option<&'a str>,
    terms: Option<String>,
}

impl<'a> Bound<'a> {
    fn new(listing: &'a Listing, filter: &ScreenFilter<'a>, subject: Option<&'a str>) -> Self {
        Self {
            listing,
            tier: filter.tier(),
            sort: filter.sort,
            subject,
            terms: filter.terms(),
        }
    }

    /// Its parameters, then `more`.
    fn with<'p>(
        &'p self,
        more: &[(&'static str, &'p dyn rusqlite::ToSql)],
    ) -> Vec<(&'static str, &'p dyn rusqlite::ToSql)> {
        let l = self.listing;
        let mut out: Vec<(&'static str, &'p dyn rusqlite::ToSql)> = vec![
            (":listed", &l.listed),
            (":mins", &l.mins),
            (":says", &l.says),
            (":you", &l.you),
            (":reflection", &l.reflection),
            (":tier", &self.tier),
            (":sort", &self.sort),
            (":subject", &self.subject),
            (":terms", &self.terms),
        ];
        out.extend_from_slice(more);
        out
    }
}

impl Listed<'_, '_> {
    /// The rows' common table, then `tail`.
    fn sql(tail: &str) -> String {
        format!("{ROWS_SQL} {tail}")
    }

    /// The tiles' and filters' counts (one grouped read).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn counts(&self) -> Result<ScreenCounts, MemoryError> {
        let sql = Self::sql(
            "SELECT sort,
                COALESCE(SUM(archived_at IS NULL AND tier = 'short'), 0),
                COALESCE(SUM(archived_at IS NULL AND tier = 'mid'), 0),
                COALESCE(SUM(archived_at IS NULL AND tier = 'long'), 0),
                COALESCE(SUM(archived_at IS NOT NULL), 0)
             FROM items GROUP BY sort ORDER BY sort",
        );
        let l = self.listing;
        let mut stmt = self.conn.prepare(&sql)?;
        let mut out = ScreenCounts::default();
        let rows = stmt.query_map(
            named_params! {
                ":listed": l.listed, ":mins": l.mins, ":you": l.you,
                ":reflection": l.reflection,
            },
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    [row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?].map(n64),
                ))
            },
        )?;
        for row in rows {
            let (sort, [short_n, mid_n, long_n, away_n]) = row?;
            out.short += short_n;
            out.mid += mid_n;
            out.long += long_n;
            out.away += away_n;
            out.sorts.push((sort, short_n + mid_n + long_n));
        }
        Ok(out)
    }

    /// One page of rows, grouped by subject (its key), newest use first in
    /// each, after the cursor `(subject, rank, id)` of the page before; at
    /// most `limit` (≤ [`PAGE_MAX`]).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn page(
        &self,
        filter: &ScreenFilter<'_>,
        after: Option<(&str, i64, i64)>,
        limit: u32,
    ) -> Result<Vec<ItemRow>, MemoryError> {
        let sql = Self::sql(&format!(
            "SELECT {ITEM_COLUMNS} FROM items WHERE {} AND (:a_subject IS NULL
                OR subject > :a_subject
                OR (subject = :a_subject AND (rnk < :a_rank OR (rnk = :a_rank AND id < :a_id))))
             ORDER BY subject ASC, rnk DESC, id DESC LIMIT :limit",
            filter_sql()
        ));
        let bound = Bound::new(self.listing, filter, filter.subject);
        let (a_subject, a_rank, a_id) =
            (after.map(|a| a.0), after.map(|a| a.1), after.map(|a| a.2));
        let limit = limit.clamp(1, PAGE_MAX);
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt
            .query_map(
                bound
                    .with(&[
                        (":a_subject", &a_subject),
                        (":a_rank", &a_rank),
                        (":a_id", &a_id),
                        (":limit", &limit),
                    ])
                    .as_slice(),
                item_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// How many rows the filter holds.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn total(&self, filter: &ScreenFilter<'_>) -> Result<u64, MemoryError> {
        let sql = Self::sql(&format!(
            "SELECT COUNT(*) FROM items WHERE {}",
            filter_sql()
        ));
        let bound = Bound::new(self.listing, filter, filter.subject);
        let n: i64 = self
            .conn
            .query_row(&sql, bound.with(&[]).as_slice(), |row| row.get(0))?;
        Ok(n64(n))
    }

    /// One row by its node key, when it is listed.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn item(&self, key: &str) -> Result<Option<ItemRow>, MemoryError> {
        let sql = Self::sql(&format!(
            "SELECT {ITEM_COLUMNS} FROM items WHERE key = :key"
        ));
        let l = self.listing;
        Ok(self
            .conn
            .query_row(
                &sql,
                named_params! {
                    ":listed": l.listed, ":mins": l.mins, ":you": l.you,
                    ":reflection": l.reflection, ":key": key,
                },
                item_row,
            )
            .optional()?)
    }

    /// The subjects the filtered rows are about (the filter's subject
    /// left out), most rows first, after the cursor `(rows, key)` of the
    /// page before; at most `limit`.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn subjects(
        &self,
        filter: &ScreenFilter<'_>,
        after: Option<(u64, &str)>,
        limit: u32,
    ) -> Result<Vec<SubjectRow>, MemoryError> {
        let sql = Self::sql(&format!(
            "SELECT subject, COUNT(*) AS n FROM items WHERE {} GROUP BY subject
             HAVING :a_n IS NULL OR n < :a_n OR (n = :a_n AND subject > :a_key)
             ORDER BY n DESC, subject ASC LIMIT :limit",
            filter_sql()
        ));
        let bound = Bound::new(self.listing, filter, None);
        let (a_n, a_key) = (
            after.map(|a| i64::try_from(a.0).unwrap_or(i64::MAX)),
            after.map(|a| a.1),
        );
        let limit = limit.clamp(1, PAGE_MAX);
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt
            .query_map(
                bound
                    .with(&[(":a_n", &a_n), (":a_key", &a_key), (":limit", &limit)])
                    .as_slice(),
                |row| {
                    Ok(SubjectRow {
                        key: row.get(0)?,
                        rows: n64(row.get(1)?),
                    })
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// How many subjects the filtered rows are about.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn subject_count(&self, filter: &ScreenFilter<'_>) -> Result<u64, MemoryError> {
        let sql = Self::sql(&format!(
            "SELECT COUNT(DISTINCT subject) FROM items WHERE {}",
            filter_sql()
        ));
        let bound = Bound::new(self.listing, filter, None);
        let n: i64 = self
            .conn
            .query_row(&sql, bound.with(&[]).as_slice(), |row| row.get(0))?;
        Ok(n64(n))
    }

    /// The rows put away after `after_ms` up to `until_ms` (a pass's
    /// window), newest first, at most `limit`; with how many there are.
    /// One brought back since is no longer among them.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn put_away(
        &self,
        after_ms: Option<i64>,
        until_ms: i64,
        limit: u32,
    ) -> Result<(Vec<ItemRow>, u64), MemoryError> {
        let window = "archived_at IS NOT NULL AND (:after IS NULL OR archived_at > :after)
             AND archived_at <= :until";
        let l = self.listing;
        let mut stmt = self.conn.prepare(&Self::sql(&format!(
            "SELECT {ITEM_COLUMNS} FROM items WHERE {window}
             ORDER BY archived_at DESC, id DESC LIMIT :limit"
        )))?;
        let rows = stmt
            .query_map(
                named_params! {
                    ":listed": l.listed, ":mins": l.mins, ":you": l.you,
                    ":reflection": l.reflection,
                    ":after": after_ms, ":until": until_ms, ":limit": limit.clamp(1, PAGE_MAX),
                },
                item_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let n: i64 = self.conn.query_row(
            &Self::sql(&format!("SELECT COUNT(*) FROM items WHERE {window}")),
            named_params! {
                ":listed": l.listed, ":mins": l.mins, ":you": l.you,
                ":reflection": l.reflection, ":after": after_ms, ":until": until_ms,
            },
            |row| row.get(0),
        )?;
        Ok((rows, n64(n)))
    }
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
