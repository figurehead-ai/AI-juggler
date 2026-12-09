//! The cost table a page at a time (0.1.5 review: Usage read every
//! usage event and drew every session × model × day row at once).
//!
//! 0.1.8: a row is one session's UTC day, its models folded together
//! (the maintainer saw near-duplicate rows, one per model a session used
//! that day). Pages are keyset ones: newest day first, then the session
//! id, so a row added meanwhile never shifts or repeats what was shown.

use rusqlite::params;

use super::{EVENT_COLUMNS, UsageRepo, event_row};
use crate::error::CoreError;
use crate::quota::UsageEvent;

const DAY_MS: i64 = 86_400_000;

/// An event's UTC day, negated (newest first), as `idx_usage_day_session`
/// keys it ([`super::DERIVED`]): the same text, so the index serves it.
const DAY_KEY: &str = "-(ts / 86400000)";
/// An event's session as the index keys it.
const SESSION_KEY: &str = "COALESCE(session, '')";
/// The events, read through the cost table's index (made at every open).
const BY_DAY: &str = "usage_events INDEXED BY idx_usage_day_session";

/// One row's place: its UTC day (days since the epoch) and its session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostDay {
    /// Days since 1970-01-01, UTC.
    pub day: i64,
    /// The session it's in (`""` when the events name none).
    pub session: String,
}

impl UsageRepo<'_> {
    /// Up to `limit` session days of `account` (every account when
    /// `None`), newest day first, after `after` (`(day, session)` of the
    /// last one shown).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn cost_days_page(
        &self,
        account: Option<&str>,
        after: Option<(i64, &str)>,
        limit: usize,
    ) -> Result<Vec<CostDay>, CoreError> {
        // 0.5.7: walked in order on `idx_usage_day_session` from the last
        // row shown (a seek), so a page reads about its own rows; before,
        // every page read and sorted all of `usage_events`. The first page
        // starts before every day.
        let (after_day, after_session) =
            after.map_or((i64::MIN, ""), |(day, session)| (-day, session));
        let mut stmt = self.conn.prepare(&format!(
            "SELECT DISTINCT {DAY_KEY} AS dayn, {SESSION_KEY} AS skey
               FROM {BY_DAY}
              WHERE (?1 IS NULL OR account = ?1)
                AND {DAY_KEY} >= ?2 AND ({DAY_KEY} > ?2 OR {SESSION_KEY} > ?3)
              ORDER BY dayn, skey
              LIMIT ?4"
        ))?;
        let rows = stmt.query_map(
            params![
                account,
                after_day,
                after_session,
                i64::try_from(limit).unwrap_or(i64::MAX)
            ],
            |row| {
                Ok(CostDay {
                    day: -row.get::<_, i64>(0)?,
                    session: row.get(1)?,
                })
            },
        )?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// How many session days `account` (every account when `None`) has.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn cost_day_count(&self, account: Option<&str>) -> Result<u64, CoreError> {
        let count: i64 = self.conn.query_row(
            &format!(
                "SELECT COUNT(*) FROM (SELECT DISTINCT {DAY_KEY}, {SESSION_KEY}
                   FROM {BY_DAY} WHERE (?1 IS NULL OR account = ?1))"
            ),
            params![account],
            |row| row.get(0),
        )?;
        Ok(u64::try_from(count).unwrap_or(0))
    }

    /// The events of `account` (every account when `None`) in the UTC
    /// days `first..=last`, oldest first: what one page's buckets fold.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn events_in_days(
        &self,
        account: Option<&str>,
        first: i64,
        last: i64,
    ) -> Result<Vec<UsageEvent>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {EVENT_COLUMNS}
                  WHERE (?1 IS NULL OR e.account = ?1) AND e.ts >= ?2 AND e.ts < ?3
                    AND -(e.ts / 86400000) BETWEEN ?4 AND ?5
                  ORDER BY e.ts"
        ))?;
        // The days' range again as the index keys them (0.5.7): with every
        // account, only `idx_usage_day_session` narrows it to the page.
        let rows = stmt.query_map(
            params![
                account,
                first.saturating_mul(DAY_MS),
                last.saturating_add(1).saturating_mul(DAY_MS),
                last.saturating_neg(),
                first.saturating_neg()
            ],
            event_row,
        )?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::DAY_MS;
    use crate::model::{Confidence, TokenCounts};
    use crate::quota::{UsageDetail, UsageEvent, UsageSource};
    use crate::storage::Storage;

    fn event(account: &str, session: Option<&str>, ts: i64, key: u64) -> UsageEvent {
        UsageEvent {
            account: account.into(),
            session: session.map(Into::into),
            ts,
            model: None,
            tokens: TokenCounts {
                output: key,
                ..TokenCounts::default()
            },
            credits: None,
            usd_est: None,
            source: UsageSource::Transcript,
            confidence: Confidence::Measured,
            detail: UsageDetail::default(),
            msg_uuid: Some(format!("m{key}")),
        }
    }

    /// Five days, two accounts, sessions spread over them (one day with
    /// no session), several events a session day.
    fn store() -> Storage {
        let storage = Storage::open_in_memory().unwrap();
        let mut events = Vec::new();
        let mut key = 0;
        for day in 20_000..20_005_i64 {
            for (account, session) in [
                ("a", Some("s1")),
                ("a", Some("s2")),
                ("b", Some("s3")),
                ("b", if day == 20_002 { None } else { Some("s4") }),
            ] {
                for hour in [1, 9, 23] {
                    key += 1;
                    events.push(event(
                        account,
                        session,
                        day * DAY_MS + hour * 3_600_000,
                        key,
                    ));
                }
            }
        }
        storage.usage().insert_events(&events).unwrap();
        storage
    }

    /// Every session day by pages of `limit`, as the cost table pages.
    fn pages(storage: &Storage, account: Option<&str>, limit: usize) -> Vec<(i64, String)> {
        let usage = storage.usage();
        let mut out: Vec<(i64, String)> = Vec::new();
        loop {
            let after = out.last().map(|(day, session)| (*day, session.as_str()));
            let page = usage.cost_days_page(account, after, limit).unwrap();
            if page.is_empty() {
                return out;
            }
            out.extend(page.into_iter().map(|row| (row.day, row.session)));
        }
    }

    /// 0.5.7: the pages walk every session day once, newest day first,
    /// then by session, for every account and for one; the count agrees.
    #[test]
    fn pages_walk_every_session_day_once_newest_first() {
        let storage = store();
        let all = pages(&storage, None, 3);
        assert_eq!(all.len(), 20);
        assert_eq!(all[0], (20_004, "s1".to_owned()));
        assert_eq!(all[19], (20_000, "s4".to_owned()));
        assert!(
            all.contains(&(20_002, String::new())),
            "a day with no session"
        );
        let mut sorted = all.clone();
        sorted.sort_by(|x, y| y.0.cmp(&x.0).then_with(|| x.1.cmp(&y.1)));
        sorted.dedup();
        assert_eq!(all, sorted, "newest first, then session, no repeat");
        let b = pages(&storage, Some("b"), 2);
        assert_eq!(b.len(), 10);
        assert!(b.iter().all(|(_, s)| s != "s1" && s != "s2"));
        assert_eq!(storage.usage().cost_day_count(None).unwrap(), 20);
        assert_eq!(storage.usage().cost_day_count(Some("b")).unwrap(), 10);
        // A page's events are its days', every account's.
        let events = storage
            .usage()
            .events_in_days(None, 20_003, 20_004)
            .unwrap();
        assert_eq!(events.len(), 2 * 4 * 3);
        assert!(events.windows(2).all(|w| w[0].ts <= w[1].ts));
        let one = storage
            .usage()
            .events_in_days(Some("a"), 20_000, 20_000)
            .unwrap();
        assert_eq!(one.len(), 2 * 3);
    }

    /// 0.5.7: a page is a seek on the cost table's index, never a scan
    /// and sort of every event (it held the storage lock for seconds at
    /// launch on a heavy user's 1.3 M events), and so is a page's events.
    #[test]
    fn a_page_seeks_the_index_instead_of_sorting_every_event() {
        let storage = store();
        let plan = |sql: &str| -> String {
            let mut stmt = storage
                .conn
                .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                .unwrap();
            let rows = stmt
                .query_map([], |row| row.get::<_, String>(3))
                .unwrap()
                .map(Result::unwrap)
                .collect::<Vec<_>>();
            rows.join(" | ")
        };
        let days = format!(
            "SELECT DISTINCT {k} AS dayn, {s} AS skey FROM {b}
              WHERE (NULL IS NULL OR account = NULL)
                AND {k} >= -20003 AND ({k} > -20003 OR {s} > 's2')
              ORDER BY dayn, skey LIMIT 61",
            k = super::DAY_KEY,
            s = super::SESSION_KEY,
            b = super::BY_DAY
        );
        let p = plan(&days);
        assert!(
            p.contains("SEARCH usage_events USING INDEX idx_usage_day_session"),
            "{p}"
        );
        assert!(!p.contains("TEMP B-TREE"), "{p}");
        let events = "SELECT e.ts FROM usage_events e
              WHERE e.ts >= 0 AND e.ts < 1 AND -(e.ts / 86400000) BETWEEN -20004 AND -20003
              ORDER BY e.ts";
        assert!(
            plan(events).contains("idx_usage_day_session"),
            "{}",
            plan(events)
        );
    }
}
