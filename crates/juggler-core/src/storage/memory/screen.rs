//! The Bot memory screen's reads (0.5.6): what Bot keeps, a page at a
//! time, with its tier as the world model holds it; the turns a memory was
//! used in; the upkeep passes ("dreaming") with what each put away.
//!
//! Every read is bounded: a page is at most [`PAGE_MAX`] rows by a keyset
//! cursor, never the whole table; counts are one `COUNT(*)` each. Nothing
//! here writes.
//!
//! **What is not stored** (so not shown as if it were): when a node moved
//! between tiers (the idle pass sets `tier` in place, with no time), and
//! which nodes a pass promoted, demoted or merged (its log event holds
//! counts only). What a pass put away is found by the node's own
//! `archived_at`, which only the idle pass sets: a node put away between
//! the pass before and this one was put away by this one.

use rusqlite::{Connection, OptionalExtension, params};

use super::types::MemoryError;

/// The most rows one read returns.
pub const PAGE_MAX: u32 = 100;

/// The node kinds the screen lists: what Bot keeps, not the pointers to
/// AI Juggler's own records (a session, an App, a project…), which are
/// read live and shown only as what an item is connected to.
pub const ITEM_KINDS: &[&str] = &[
    "memory",
    "fact",
    "rule",
    "question",
    "preference",
    "behaviour",
    "turn_summary",
];

/// 0.5.7, the memory score: an entity of the user's work (a session, an
/// Account, a project, a task, a pool, an App) is listed, as a fact, while
/// the score keeps it for what happened in it: its intensity is at this
/// line, the score's engrain line (`gyrus::score::ENGRAIN_MID`, pinned by
/// a test; the SQL below spells it). Every other entity is a pointer Bot
/// keeps to read the record live, never an item.
pub const OUTCOME_LINE: f32 = 0.45;

/// What the screen lists: the memory kinds, and the entities kept for an
/// outcome ([`OUTCOME_SQL`]).
const LISTED_SQL: &str = "(kind IN ('memory', 'fact', 'rule', 'question', 'preference', \
     'behaviour', 'turn_summary') OR (kind IN ('session', 'account', 'project', 'task', \
     'pool', 'app') AND intensity >= 0.45))";

/// 0.5.7: what was learned with an `observed` record (its preference,
/// behaviour or rule nodes, props `of: observed`) is the record's own
/// structure: the record is listed once, its nodes are on its map.
const SHOWN_SQL: &str = "COALESCE(json_extract(props, '$.of'), '') <> 'observed'";

/// Where an item came from, as the screen groups it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// What the user told Bot (a name, what matters, a note, a watch).
    Told,
    /// What Bot noticed from what the user does.
    Noticed,
    /// The user's earlier questions.
    Asked,
    /// Facts and rules Bot keeps of its own.
    Facts,
}

impl Source {
    /// The stored code the screen sends.
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        Some(match code {
            "told" => Self::Told,
            "noticed" => Self::Noticed,
            "asked" => Self::Asked,
            "facts" => Self::Facts,
            _ => return None,
        })
    }

    /// Its code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Told => "told",
            Self::Noticed => "noticed",
            Self::Asked => "asked",
            Self::Facts => "facts",
        }
    }

    /// The source of a node of `kind` (its record's kind for a `memory`).
    #[must_use]
    pub fn of(kind: &str, record: Option<&str>) -> Self {
        match (kind, record) {
            ("memory", Some("observed")) | ("behaviour", _) => Self::Noticed,
            ("memory", Some("asked" | "answer")) | ("turn_summary", _) => Self::Asked,
            ("memory", _) => Self::Told,
            _ => Self::Facts,
        }
    }

    /// Its predicate over `gyrus_nodes` (static text, no input).
    const fn sql(self) -> &'static str {
        match self {
            Self::Told => {
                "(kind = 'memory' AND COALESCE(json_extract(props, '$.record'), '') \
                 NOT IN ('observed', 'asked', 'answer'))"
            }
            Self::Noticed => {
                "((kind = 'memory' AND json_extract(props, '$.record') = 'observed') \
                 OR kind = 'behaviour')"
            }
            Self::Asked => {
                "((kind = 'memory' AND json_extract(props, '$.record') IN ('asked', 'answer')) \
                 OR kind = 'turn_summary')"
            }
            Self::Facts => {
                "(kind IN ('fact', 'rule', 'question', 'preference') \
                 OR (kind IN ('session', 'account', 'project', 'task', 'pool', 'app') \
                 AND intensity >= 0.45))"
            }
        }
    }
}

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

    const fn sql(self) -> &'static str {
        match self {
            Self::Short => "archived_at IS NULL AND tier = 'short'",
            Self::Mid => "archived_at IS NULL AND tier = 'mid'",
            Self::Long => "archived_at IS NULL AND tier = 'long'",
            Self::Away => "archived_at IS NOT NULL",
        }
    }
}

/// Which items a page holds.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScreenFilter<'a> {
    /// One tier (not put away), or what was put away; every tier not put
    /// away when `None`.
    pub tier: Option<ScreenTier>,
    /// One source, or all.
    pub source: Option<Source>,
    /// Words the item's own words hold (case-insensitive), if any.
    pub words: Option<&'a str>,
}

/// One item as stored.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemRow {
    /// The node's id.
    pub id: i64,
    /// Its key (`memory:<subject>`, `turn:<id>`, …).
    pub key: String,
    /// Its kind.
    pub kind: String,
    /// A `memory` node's record kind.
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
    /// 0.5.7, the memory score: how much it matters (0..=1), when set
    /// (the model's rating or a writer's rule); `None` keeps the kind's.
    pub importance: Option<f64>,
    /// How strong the outcome it records was (0..=1).
    pub intensity: f64,
    /// That outcome's sign: -1 went wrong, 1 went well, 0 neither.
    pub valence: i64,
    /// The model's reason for its rating, a few words (may be empty).
    pub matters: String,
    /// When the model rated it, if it has.
    pub rated: Option<i64>,
}

impl ItemRow {
    /// The time the list sorts by: its last use, else when it was said.
    #[must_use]
    pub fn rank(&self) -> i64 {
        self.last_used.unwrap_or(self.as_of).max(self.as_of)
    }

    /// Where it came from.
    #[must_use]
    pub fn source(&self) -> Source {
        Source::of(&self.kind, self.record.as_deref())
    }
}

const ITEM_COLUMNS: &str = "id, key, kind, json_extract(props, '$.record'), label, untrusted, \
     tier, priority, authority, as_of, last_used, use_count, archived_at, created, \
     importance, intensity, valence, matters, rated";

const RANK_SQL: &str = "MAX(COALESCE(last_used, as_of), as_of)";

fn item_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ItemRow> {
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
        intensity: row.get(15)?,
        valence: row.get(16)?,
        matters: row.get(17)?,
        rated: row.get(18)?,
    })
}

/// How many items each tile and segment holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenCounts {
    /// New, not yet reused (not put away).
    pub short: u64,
    /// Reused.
    pub mid: u64,
    /// Kept until forgotten.
    pub long: u64,
    /// Put away by the idle pass (out of every walk, kept).
    pub away: u64,
    /// Told, of those not put away.
    pub told: u64,
    /// Noticed, of those not put away.
    pub noticed: u64,
    /// Asked, of those not put away.
    pub asked: u64,
    /// Facts and rules, of those not put away.
    pub facts: u64,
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

/// One upkeep pass, as its log event holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    /// The event's sequence number (the page's cursor).
    pub seq: i64,
    /// When it ended.
    pub at_ms: i64,
    /// When the pass before it ended (what it put away is after this).
    pub after_ms: Option<i64>,
    /// Its counts (`world`: promoted, decayed, archived, folded, merged…).
    pub payload: serde_json::Value,
}

/// A pass changed something: the sum of its event's change counts (the
/// salience rewrites alone don't count: nothing the screen shows moved).
const CHANGED_SQL: &str = "(COALESCE(json_extract(payload, '$.world.promoted'), 0)
    + COALESCE(json_extract(payload, '$.world.decayed'), 0)
    + COALESCE(json_extract(payload, '$.world.archived'), 0)
    + COALESCE(json_extract(payload, '$.world.folded'), 0)
    + COALESCE(json_extract(payload, '$.world.proposed'), 0)
    + COALESCE(json_extract(payload, '$.world.merged'), 0)
    + COALESCE(json_extract(payload, '$.world.pruned'), 0)) > 0";

fn like_pattern(words: &str) -> String {
    let mut out = String::with_capacity(words.len() + 2);
    out.push('%');
    for c in words.trim().chars() {
        if matches!(c, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('%');
    out
}

/// The words predicate: a memory's current record, a turn's question, or
/// a node's own trusted label holds them.
const WORDS_SQL: &str = "(?1 IS NULL
    OR (kind = 'memory' AND substr(key, 8) IN (
        SELECT subject_id FROM memory_records
        WHERE superseded_by IS NULL AND untrusted = 0 AND text LIKE ?1 ESCAPE '\\'))
    OR (kind = 'turn_summary' AND substr(key, 6) IN (
        SELECT id FROM chat_turns WHERE redacted = 0 AND question LIKE ?1 ESCAPE '\\'))
    OR (untrusted = 0 AND label != '' AND label LIKE ?1 ESCAPE '\\'))";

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

    /// 0.5.7: how many of the user's records the world model holds, by
    /// kind (`account`, `session`, …), the ones the upkeep put away left
    /// out; kinds with none are absent. Bot says these when asked what it
    /// knows ("my map of your work holds 8 of your 13 accounts").
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn record_nodes(&self) -> Result<Vec<(String, u64)>, MemoryError> {
        let mut stmt = self.conn.prepare(
            "SELECT kind, COUNT(*) FROM gyrus_nodes
             WHERE archived_at IS NULL
               AND kind IN ('account', 'session', 'project', 'task', 'pool', 'app')
             GROUP BY kind ORDER BY kind",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                u64::try_from(row.get::<_, i64>(1)?).unwrap_or(0),
            ))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The tiles' and segments' counts.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn counts(&self) -> Result<ScreenCounts, MemoryError> {
        let sql = format!(
            "SELECT
                COALESCE(SUM(archived_at IS NULL AND tier = 'short'), 0),
                COALESCE(SUM(archived_at IS NULL AND tier = 'mid'), 0),
                COALESCE(SUM(archived_at IS NULL AND tier = 'long'), 0),
                COALESCE(SUM(archived_at IS NOT NULL), 0),
                COALESCE(SUM(archived_at IS NULL AND {told}), 0),
                COALESCE(SUM(archived_at IS NULL AND {noticed}), 0),
                COALESCE(SUM(archived_at IS NULL AND {asked}), 0),
                COALESCE(SUM(archived_at IS NULL AND {facts}), 0)
             FROM gyrus_nodes WHERE {LISTED_SQL} AND {SHOWN_SQL}",
            told = Source::Told.sql(),
            noticed = Source::Noticed.sql(),
            asked = Source::Asked.sql(),
            facts = Source::Facts.sql(),
        );
        let n = |v: i64| u64::try_from(v).unwrap_or(0);
        Ok(self.conn.query_row(&sql, [], |row| {
            Ok(ScreenCounts {
                short: n(row.get(0)?),
                mid: n(row.get(1)?),
                long: n(row.get(2)?),
                away: n(row.get(3)?),
                told: n(row.get(4)?),
                noticed: n(row.get(5)?),
                asked: n(row.get(6)?),
                facts: n(row.get(7)?),
            })
        })?)
    }

    fn filter_sql(filter: &ScreenFilter<'_>) -> String {
        format!(
            "{LISTED_SQL} AND {SHOWN_SQL} AND {} AND {} AND {WORDS_SQL}",
            filter.tier.map_or("archived_at IS NULL", ScreenTier::sql),
            filter.source.map_or("1", Source::sql),
        )
    }

    fn words(filter: &ScreenFilter<'_>) -> Option<String> {
        filter
            .words
            .filter(|w| !w.trim().is_empty())
            .map(like_pattern)
    }

    /// One page of items, newest use first, after the cursor `(rank, id)`
    /// of the page before; at most `limit` (≤ [`PAGE_MAX`]).
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn page(
        &self,
        filter: &ScreenFilter<'_>,
        after: Option<(i64, i64)>,
        limit: u32,
    ) -> Result<Vec<ItemRow>, MemoryError> {
        let sql = format!(
            "SELECT {ITEM_COLUMNS} FROM gyrus_nodes
             WHERE {} AND (?2 IS NULL OR {RANK_SQL} < ?2 OR ({RANK_SQL} = ?2 AND id < ?3))
             ORDER BY {RANK_SQL} DESC, id DESC LIMIT ?4",
            Self::filter_sql(filter)
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt
            .query_map(
                params![
                    Self::words(filter),
                    after.map(|a| a.0),
                    after.map(|a| a.1),
                    limit.clamp(1, PAGE_MAX)
                ],
                item_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// How many items the filter holds.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn total(&self, filter: &ScreenFilter<'_>) -> Result<u64, MemoryError> {
        let sql = format!(
            "SELECT COUNT(*) FROM gyrus_nodes WHERE {}",
            Self::filter_sql(filter)
        );
        let n: i64 = self
            .conn
            .query_row(&sql, params![Self::words(filter)], |row| row.get(0))?;
        Ok(u64::try_from(n).unwrap_or(0))
    }

    /// One item by its node key.
    ///
    /// # Errors
    ///
    /// Storage failures.
    pub fn item(&self, key: &str) -> Result<Option<ItemRow>, MemoryError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {ITEM_COLUMNS} FROM gyrus_nodes WHERE key = ?1"),
                [key],
                item_row,
            )
            .optional()?)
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
        Ok((rows, u64::try_from(n).unwrap_or(0)))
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
                 AND p.verb = 'maintained' AND p.seq < e.seq ORDER BY p.seq DESC LIMIT 1)
             FROM ai_log e
             WHERE e.stream = 'memory' AND e.verb = 'maintained'
               AND (?1 IS NULL OR e.seq < ?1) AND (?2 = 0 OR {CHANGED_SQL})
             ORDER BY e.seq DESC LIMIT ?3"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt
            .query_map(params![before, changes, limit.clamp(1, PAGE_MAX)], |row| {
                let payload: String = row.get(2)?;
                Ok(Pass {
                    seq: row.get(0)?,
                    at_ms: row.get(1)?,
                    payload: serde_json::from_str(&payload).unwrap_or(serde_json::Value::Null),
                    after_ms: row.get(3)?,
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
                "SELECT COUNT(*) FROM ai_log WHERE stream = 'memory' AND verb = 'maintained'
                 AND (?1 = 0 OR {CHANGED_SQL})"
            ),
            params![changes],
            |row| row.get(0),
        )?;
        Ok(u64::try_from(n).unwrap_or(0))
    }

    /// The items put away after `after_ms` up to `until_ms` (a pass's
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
        let window = format!(
            "{LISTED_SQL} AND {SHOWN_SQL} AND archived_at IS NOT NULL
             AND (?1 IS NULL OR archived_at > ?1) AND archived_at <= ?2"
        );
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {ITEM_COLUMNS} FROM gyrus_nodes WHERE {window}
             ORDER BY archived_at DESC, id DESC LIMIT ?3"
        ))?;
        let rows = stmt
            .query_map(
                params![after_ms, until_ms, limit.clamp(1, PAGE_MAX)],
                item_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let n: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM gyrus_nodes WHERE {window}"),
            params![after_ms, until_ms],
            |row| row.get(0),
        )?;
        Ok((rows, u64::try_from(n).unwrap_or(0)))
    }
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
