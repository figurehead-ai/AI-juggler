//! The current nodes of a kind ranked by an integer prop over every one
//! (0.5.11: the strongest Patterns, never the latest few re-sorted).

use rusqlite::{Connection, params};

use super::{NODE_COLUMNS, NodeRow, node_row};
use crate::error::Result;

/// Which current nodes [`nodes_of_kind_ranked`] reads, and by what.
#[derive(Clone, Copy, Debug)]
pub struct Ranked<'a> {
    /// The integer prop they are ranked by, highest first (a missing one
    /// counts 0): a Pattern's `count`.
    pub by: &'a str,
    /// Only nodes whose `subject` prop starts with this (an entity kind's
    /// key prefix, `account:`).
    pub subject: Option<&'a str>,
    /// Only nodes with this link to the node of this key (`involves` a
    /// record: its Patterns).
    pub linked: Option<(&'a str, &'a str)>,
    /// Only nodes last stated (`as_of`) at or after this, epoch ms.
    pub since: Option<i64>,
    /// How many: the first `limit` by `by`, and every node tied with the
    /// last of them, so a caller's finer order over a tie misses none.
    pub limit: usize,
}

/// The current nodes of `kind` (no `valid_to`, not archived) ranked by an
/// integer prop in SQLite, highest first, then the latest
/// ([`Ranked`]); aliases left out. Never "the latest N, then sorted":
/// the rank is over every node of the kind.
///
/// # Errors
///
/// SQLite errors.
pub fn nodes_of_kind_ranked(
    conn: &Connection,
    kind: &str,
    ranked: Ranked<'_>,
) -> Result<Vec<NodeRow>> {
    let Some(last) = ranked.limit.checked_sub(1) else {
        return Ok(Vec::new());
    };
    let path = format!("$.{}", ranked.by);
    let subject = ranked.subject.map(|prefix| {
        let escaped: String = prefix
            .chars()
            .flat_map(|c| match c {
                '%' | '_' | '\\' => vec!['\\', c],
                c => vec![c],
            })
            .collect();
        format!("{escaped}%")
    });
    Ok(conn
        .prepare_cached(&format!(
            "WITH ranked AS MATERIALIZED (
                 SELECT id, COALESCE(CAST(json_extract(props, ?2) AS INTEGER), 0) AS r
                 FROM gyrus_nodes
                 WHERE kind = ?1 AND valid_to IS NULL AND archived_at IS NULL
                   AND (?3 IS NULL OR json_extract(props, '$.subject') LIKE ?3 ESCAPE '\\')
                   AND (?4 IS NULL OR as_of >= ?4)
                   AND (?6 IS NULL OR id IN (
                       SELECT l.src FROM gyrus_links l JOIN gyrus_nodes d ON d.id = l.dst
                       WHERE d.key = ?6 AND l.kind = ?7))
             )
             SELECT {NODE_COLUMNS} FROM gyrus_nodes JOIN ranked USING (id)
             WHERE ranked.r >= COALESCE(
                 (SELECT r FROM ranked ORDER BY r DESC LIMIT 1 OFFSET ?5),
                 -9223372036854775808)
             ORDER BY ranked.r DESC, as_of DESC, id DESC"
        ))?
        .query_map(
            params![
                kind,
                path,
                subject,
                ranked.since,
                i64::try_from(last).unwrap_or(i64::MAX),
                ranked.linked.map(|(key, _)| key),
                ranked.linked.map(|(_, link)| link)
            ],
            node_row,
        )?
        .collect::<rusqlite::Result<_>>()?)
}
