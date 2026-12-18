//! D-103.10: limit hits an earlier version credited to the wrong Account.
//! A conversation moved to another Account (ADR-0031) takes its transcript
//! along, and before 0.4.4 the hits in it were read where it landed. Which
//! Account a hit happened on is the move journal's to say, which the app
//! reads; here a hit's row is only found and moved.

use rusqlite::params;

use super::UsageRepo;
use crate::error::CoreError;
use crate::quota::{QuotaSample, UsageSource, WindowKind};
use crate::storage::write_transaction;

/// The indexes [`UsageRepo::unlinked_limit_hits`] reads by, made on every
/// open (`IF NOT EXISTS`, so no migration of their own): the hits linked
/// to no Account, newest first, and every reading of one window at one
/// instant. Without them the page read every reading once per hit linked
/// to no Account, under the storage lock: on a Mac with 340,000 readings
/// and 1,600 such hits, 20 to 40 s, and every screen waited on it (Usage
/// opened after 15 s and more). About a second to build on that store,
/// once.
pub(crate) const HITS_DERIVED: &str = "
CREATE INDEX IF NOT EXISTS idx_quota_samples_unlinked
    ON quota_samples(ts) WHERE unlinked_at IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_quota_samples_window_ts
    ON quota_samples(window, ts);
";

/// One limit hit to give back: the Account holding it wrongly, the one it
/// happened on (`None`: that one was removed, so it is no one's), and the
/// hit as its transcript records it.
pub type HitMove = (String, Option<String>, WindowKind, QuotaSample);

/// 0.5.5 J26: one folder's row of a limit hit: the folder, the hit's window
/// and the hit as its transcript records it.
pub type HitRow = (String, WindowKind, QuotaSample);

/// A stored hit's row as [`UsageRepo::limit_hits_held`] reads it: folder,
/// window, first and last instant of its run, reset, and whether it is
/// linked to no Account.
type HeldRow = (String, String, i64, i64, Option<i64>, bool);

/// 0.5.5 J26: the folders holding one limit hit already.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HitHolders {
    /// Holding it linked to their Account, sorted.
    pub linked: Vec<String>,
    /// Holding it linked to no Account (D-171: no record says whose it
    /// was), sorted.
    pub unlinked: Vec<String>,
}

/// 0.5.5 J26 (D-171): a limit hit linked to no Account, once: its window,
/// instant and reset.
#[derive(Clone, Debug, PartialEq)]
pub struct UnlinkedHit {
    /// Its window's storage name (`five_hour`, `weekly`).
    pub window: String,
    /// When it was hit, epoch ms.
    pub ts: i64,
    /// When the vendor said the window resets, epoch ms.
    pub resets_at: Option<i64>,
}

/// A hit's own row (`?1` window, `?2` instant, `?3` reset, `?4` the
/// transcript source): stored from its transcript at its instant, in its
/// window, with its reset.
const HIT_ROW: &str = "q.window = ?1 AND q.ts = ?2 AND q.resets_at IS ?3
    AND q.unlinked_at IS NULL
    AND EXISTS (SELECT 1 FROM quota_sample_sources s
        WHERE s.account = q.account AND s.window = q.window AND s.ts = q.ts
          AND s.source = ?4)";

impl UsageRepo<'_> {
    /// The Accounts holding the limit hit `(kind, hit)` as a row of its
    /// own: stored from a transcript ([`UsageSource::ApiRetry`]) at its
    /// instant, in its window, with its reset.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn limit_hit_holders(
        &self,
        kind: WindowKind,
        hit: &QuotaSample,
    ) -> Result<Vec<String>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT q.account FROM quota_samples q WHERE {HIT_ROW} ORDER BY q.account"
        ))?;
        let rows = stmt.query_map(
            params![
                kind.as_str(),
                hit.ts,
                hit.resets_at,
                UsageSource::ApiRetry.as_str()
            ],
            |row| row.get(0),
        )?;
        rows.collect::<Result<_, _>>().map_err(CoreError::Storage)
    }

    /// Gives limit hits back (D-103.10), in ONE transaction: each hit's row
    /// taken off the Account holding it wrongly and put on the one it
    /// happened on, whole (the span it held too), unless that one holds
    /// that instant already; on none when that one was removed. A row
    /// that isn't the hit's own ([`Self::limit_hit_holders`]) is never
    /// touched. Returns how many rows were taken off.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; the transaction
    /// rolls back atomically, so nothing moved.
    pub fn give_back_limit_hits(&self, moves: &[HitMove]) -> Result<usize, CoreError> {
        let tx = write_transaction(self.conn)?;
        let source = UsageSource::ApiRetry.as_str();
        let mut taken = 0;
        for (from, to, kind, hit) in moves {
            let window = kind.as_str();
            let held: bool = tx.query_row(
                &format!(
                    "SELECT EXISTS (SELECT 1 FROM quota_samples q
                         WHERE q.account = ?5 AND {HIT_ROW})"
                ),
                params![window, hit.ts, hit.resets_at, source, from],
                |row| row.get(0),
            )?;
            if !held {
                continue;
            }
            let key = params![from, window, hit.ts];
            if let Some(to) = to {
                let put = tx.execute(
                    "INSERT OR IGNORE INTO quota_samples
                         (account, window, ts, used_pct, resets_at, confidence, last_seen)
                     SELECT ?4, window, ts, used_pct, resets_at, confidence, last_seen
                     FROM quota_samples WHERE account = ?1 AND window = ?2 AND ts = ?3",
                    params![from, window, hit.ts, to],
                )?;
                if put == 1 {
                    tx.execute(
                        "INSERT OR REPLACE INTO quota_sample_sources (account, window, ts, source)
                         VALUES (?1, ?2, ?3, ?4)",
                        params![to, window, hit.ts, source],
                    )?;
                    // AJ-E3210: the Account it was read under goes with it.
                    tx.execute(
                        "INSERT OR REPLACE INTO quota_sample_sign_ins (account, window, ts, signed_in_as)
                         SELECT ?4, window, ts, signed_in_as FROM quota_sample_sign_ins
                         WHERE account = ?1 AND window = ?2 AND ts = ?3",
                        params![from, window, hit.ts, to],
                    )?;
                }
            }
            tx.execute(
                "DELETE FROM quota_sample_sources WHERE account = ?1 AND window = ?2 AND ts = ?3",
                key,
            )?;
            tx.execute(
                "DELETE FROM quota_sample_sign_ins WHERE account = ?1 AND window = ?2 AND ts = ?3",
                key,
            )?;
            taken += tx.execute(
                "DELETE FROM quota_samples WHERE account = ?1 AND window = ?2 AND ts = ?3",
                key,
            )?;
        }
        tx.commit()?;
        Ok(taken)
    }

    /// 0.5.5 J26: for each limit hit of `hits`, the Accounts (folders)
    /// holding it already, in ONE read: a row of its own from a transcript
    /// in its window with its reset, at its instant or holding it (a hit
    /// read again within the held gap lengthens the first one's run, V50).
    /// A hit another folder holds is a copy there (a moved or copied
    /// transcript): it is counted once.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn limit_hits_held(
        &self,
        hits: &[(WindowKind, QuotaSample)],
    ) -> Result<Vec<HitHolders>, CoreError> {
        let (Some(first), Some(last)) = (
            hits.iter().map(|(_, hit)| hit.ts).min(),
            hits.iter().map(|(_, hit)| hit.ts).max(),
        ) else {
            return Ok(Vec::new());
        };
        let mut stmt = self.conn.prepare(
            "SELECT q.account, q.window, q.ts, COALESCE(q.last_seen, q.ts), q.resets_at,
                    q.unlinked_at IS NOT NULL
             FROM quota_sample_sources s
             JOIN quota_samples q ON q.account = s.account AND q.window = s.window AND q.ts = s.ts
             WHERE s.source = ?1 AND q.ts <= ?3 AND COALESCE(q.last_seen, q.ts) >= ?2",
        )?;
        let rows: Vec<HeldRow> = stmt
            .query_map(
                params![UsageSource::ApiRetry.as_str(), first, last],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )?
            .collect::<Result<_, _>>()?;
        Ok(hits
            .iter()
            .map(|(kind, hit)| {
                let mut out = HitHolders::default();
                for (account, window, from, to, resets, unlinked) in &rows {
                    if window == kind.as_str()
                        && *resets == hit.resets_at
                        && (*from..=*to).contains(&hit.ts)
                    {
                        if *unlinked {
                            out.unlinked.push(account.clone());
                        } else {
                            out.linked.push(account.clone());
                        }
                    }
                }
                for list in [&mut out.linked, &mut out.unlinked] {
                    list.sort();
                    list.dedup();
                }
                out
            })
            .collect())
    }

    /// 0.5.5 J26: every limit hit more than one Account (folder) holds,
    /// linked to its Account, as a row of its own (a transcript seen in two folders, read in each
    /// before a hit was counted once), with its holders, oldest first.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn limit_hits_held_twice(
        &self,
    ) -> Result<Vec<(WindowKind, QuotaSample, Vec<String>)>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT q.window, q.ts, q.resets_at, group_concat(q.account, char(10))
             FROM quota_sample_sources s
             JOIN quota_samples q ON q.account = s.account AND q.window = s.window AND q.ts = s.ts
             WHERE s.source = ?1 AND q.unlinked_at IS NULL
             GROUP BY q.window, q.ts, q.resets_at
             HAVING count(*) > 1
             ORDER BY q.ts",
        )?;
        let rows = stmt.query_map(params![UsageSource::ApiRetry.as_str()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<i64>>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (window, ts, resets_at, holders) = row?;
            let kind = match window.as_str() {
                "five_hour" => WindowKind::FiveHour,
                "weekly" => WindowKind::Weekly { anchor_ms: None },
                "monthly" => WindowKind::Monthly,
                _ => continue,
            };
            let mut holders: Vec<String> = holders.split('\n').map(str::to_owned).collect();
            holders.sort();
            let hit = QuotaSample {
                ts,
                used_pct: 100.0,
                resets_at,
                confidence: crate::model::Confidence::Measured,
                held_until: None,
            };
            out.push((kind, hit, holders));
        }
        Ok(out)
    }

    /// 0.5.5 J26 (D-171): links these folders' rows of limit hits to no
    /// Account, in ONE transaction, as of `at_ms`: kept whole (never
    /// deleted), shown on no card. A row already unlinked, or that isn't
    /// the hit's own, is left. Returns how many rows were unlinked.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; nothing changed then.
    pub fn unlink_limit_hits(&self, rows: &[HitRow], at_ms: i64) -> Result<usize, CoreError> {
        let tx = write_transaction(self.conn)?;
        let mut done = 0;
        for (account, kind, hit) in rows {
            done += tx.execute(
                &format!(
                    "UPDATE quota_samples AS q SET unlinked_at = ?6
                     WHERE q.account = ?5 AND {HIT_ROW}"
                ),
                params![
                    kind.as_str(),
                    hit.ts,
                    hit.resets_at,
                    UsageSource::ApiRetry.as_str(),
                    account,
                    at_ms
                ],
            )?;
        }
        tx.commit()?;
        Ok(done)
    }

    /// 0.5.5 J26 (D-171): links these folders' rows of limit hits to their
    /// Account again (a move record says whose they were), in ONE
    /// transaction. Returns how many rows were linked.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; nothing changed then.
    pub fn relink_limit_hits(&self, rows: &[HitRow]) -> Result<usize, CoreError> {
        let tx = write_transaction(self.conn)?;
        let mut done = 0;
        for (account, kind, hit) in rows {
            done += tx.execute(
                "UPDATE quota_samples SET unlinked_at = NULL
                 WHERE account = ?1 AND window = ?2 AND ts = ?3 AND resets_at IS ?4
                   AND unlinked_at IS NOT NULL",
                params![account, kind.as_str(), hit.ts, hit.resets_at],
            )?;
        }
        tx.commit()?;
        Ok(done)
    }

    /// 0.5.5 J26 (D-171): the limit hits linked to no Account, each once
    /// (however many folders hold a row of it), newest first, `limit` of
    /// them before `before_ms` (`None`: from the newest), for History and
    /// Usage's "Not linked to an account".
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn unlinked_limit_hits(
        &self,
        before_ms: Option<i64>,
        limit: usize,
    ) -> Result<Vec<UnlinkedHit>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT q.window, q.ts, q.resets_at FROM quota_samples q
             JOIN quota_sample_sources s
               ON s.account = q.account AND s.window = q.window AND s.ts = q.ts
             WHERE q.unlinked_at IS NOT NULL AND s.source = ?1 AND q.ts < ?2
               AND NOT EXISTS (SELECT 1 FROM quota_samples o
                 WHERE o.window = q.window AND o.ts = q.ts AND o.resets_at IS q.resets_at
                   AND o.unlinked_at IS NULL)
             ORDER BY q.ts DESC, q.window
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(
            params![
                UsageSource::ApiRetry.as_str(),
                before_ms.unwrap_or(i64::MAX),
                i64::try_from(limit).unwrap_or(i64::MAX)
            ],
            |row| {
                Ok(UnlinkedHit {
                    window: row.get(0)?,
                    ts: row.get(1)?,
                    resets_at: row.get(2)?,
                })
            },
        )?;
        rows.collect::<Result<_, _>>().map_err(CoreError::Storage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Confidence;
    use crate::storage::Storage;

    fn hit(ts: i64) -> QuotaSample {
        QuotaSample {
            ts,
            used_pct: 100.0,
            resets_at: Some(ts + 3_600_000),
            confidence: Confidence::Measured,
            held_until: None,
        }
    }

    #[test]
    fn a_hit_goes_whole_to_the_account_it_happened_on_and_nothing_else_moves() {
        let storage = Storage::open_in_memory().unwrap();
        let usage = storage.usage();
        let five = WindowKind::FiveHour;
        // The hit, hit again a minute on (one held row), on `b`; another
        // reading at the same instant from elsewhere on `c`.
        let again = QuotaSample {
            ts: 61_000,
            ..hit(1_000)
        };
        usage
            .insert_sourced_samples(&[
                ("b".into(), five, hit(1_000), UsageSource::ApiRetry),
                ("b".into(), five, again, UsageSource::ApiRetry),
                ("c".into(), five, hit(1_000), UsageSource::Statusline),
            ])
            .unwrap();
        assert_eq!(usage.limit_hit_holders(five, &hit(1_000)).unwrap(), ["b"]);
        let given = [("b".to_owned(), Some("a".to_owned()), five, hit(1_000))];
        assert_eq!(usage.give_back_limit_hits(&given).unwrap(), 1);
        assert_eq!(usage.limit_hit_holders(five, &hit(1_000)).unwrap(), ["a"]);
        let on_a = usage.sourced_samples_for_account("a", five).unwrap();
        assert_eq!(
            on_a.iter()
                .map(|(sample, source)| (sample.ts, sample.held_until, *source))
                .collect::<Vec<_>>(),
            [
                (1_000, Some(61_000), Some(UsageSource::ApiRetry)),
                (61_000, None, Some(UsageSource::ApiRetry))
            ],
            "whole, the span it held too"
        );
        assert!(
            usage
                .sourced_samples_for_account("b", five)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            usage.sourced_samples_for_account("c", five).unwrap().len(),
            1
        );
        // Again: nothing is held wrongly, nothing moves.
        assert_eq!(usage.give_back_limit_hits(&given).unwrap(), 0);
        // A hit whose Account was removed is taken off, onto no one.
        usage
            .insert_sourced_samples(&[("b".into(), five, hit(9_000_000), UsageSource::ApiRetry)])
            .unwrap();
        let gone = [("b".to_owned(), None, five, hit(9_000_000))];
        assert_eq!(usage.give_back_limit_hits(&gone).unwrap(), 1);
        assert!(
            usage
                .limit_hit_holders(five, &hit(9_000_000))
                .unwrap()
                .is_empty()
        );
    }

    /// J26: who holds a hit already, its run included (a hit read again a
    /// minute on lengthens the first row), and the hits two folders hold.
    #[test]
    fn a_hit_is_held_at_its_instant_or_in_its_run_and_two_holders_are_found() {
        let storage = Storage::open_in_memory().unwrap();
        let usage = storage.usage();
        let five = WindowKind::FiveHour;
        let again = QuotaSample {
            ts: 61_000,
            ..hit(1_000)
        };
        usage
            .insert_sourced_samples(&[
                ("a".into(), five, hit(1_000), UsageSource::ApiRetry),
                ("a".into(), five, again, UsageSource::ApiRetry),
                ("b".into(), five, hit(1_000), UsageSource::ApiRetry),
                // Not a hit: a meter's reading at another instant.
                ("c".into(), five, hit(30_000), UsageSource::Statusline),
            ])
            .unwrap();
        let other_reset = QuotaSample {
            resets_at: Some(1),
            ..hit(1_000)
        };
        let held = usage
            .limit_hits_held(&[
                (five, hit(1_000)),
                (five, again),
                (five, hit(30_000)),
                (five, other_reset),
                (WindowKind::Weekly { anchor_ms: None }, hit(1_000)),
            ])
            .unwrap();
        assert_eq!(
            held.iter()
                .map(|held| held.linked.clone())
                .collect::<Vec<_>>(),
            [
                vec!["a".to_owned(), "b".to_owned()],
                vec!["a".to_owned()],
                Vec::new(),
                Vec::new(),
                Vec::new()
            ]
        );
        assert!(held.iter().all(|held| held.unlinked.is_empty()));
        assert!(usage.limit_hits_held(&[]).unwrap().is_empty());
        let twice = usage.limit_hits_held_twice().unwrap();
        assert_eq!(twice.len(), 1, "{twice:?}");
        assert_eq!((twice[0].0, twice[0].1.ts), (five, 1_000));
        assert_eq!(twice[0].1.resets_at, hit(1_000).resets_at);
        assert_eq!(twice[0].2, ["a", "b"]);
    }

    /// J26 (D-171): a hit unlinked is kept whole, shown under no folder's
    /// readings, listed once as linked to no Account, and can be linked
    /// again; nothing is ever deleted.
    #[test]
    fn an_unlinked_hit_is_kept_whole_listed_once_and_can_be_linked_again() {
        let storage = Storage::open_in_memory().unwrap();
        let usage = storage.usage();
        let five = WindowKind::FiveHour;
        usage
            .insert_sourced_samples(&[
                ("a".into(), five, hit(1_000), UsageSource::ApiRetry),
                ("b".into(), five, hit(1_000), UsageSource::ApiRetry),
                ("a".into(), five, hit(9_000_000), UsageSource::ApiRetry),
                ("c".into(), five, hit(5_000), UsageSource::Statusline),
            ])
            .unwrap();
        let count = |conn: &rusqlite::Connection| -> i64 {
            conn.query_row("SELECT count(*) FROM quota_samples", [], |row| row.get(0))
                .unwrap()
        };
        let before = count(storage.raw_conn());
        let rows = [
            ("a".to_owned(), five, hit(1_000)),
            ("b".to_owned(), five, hit(1_000)),
            // Not a hit's own row: left.
            ("c".to_owned(), five, hit(5_000)),
        ];
        assert_eq!(usage.unlink_limit_hits(&rows, 42).unwrap(), 2);
        assert_eq!(
            usage.unlink_limit_hits(&rows, 43).unwrap(),
            0,
            "again: nothing"
        );
        assert_eq!(count(storage.raw_conn()), before, "nothing deleted");
        assert_eq!(
            usage
                .sourced_samples_for_account("a", five)
                .unwrap()
                .iter()
                .map(|(sample, _)| sample.ts)
                .collect::<Vec<_>>(),
            [9_000_000],
            "a's card reads only its linked hit"
        );
        assert!(
            usage
                .sourced_samples_for_account("b", five)
                .unwrap()
                .is_empty()
        );
        assert!(
            usage
                .limit_hit_holders(five, &hit(1_000))
                .unwrap()
                .is_empty()
        );
        assert!(usage.limit_hits_held_twice().unwrap().is_empty());
        let held = usage.limit_hits_held(&[(five, hit(1_000))]).unwrap();
        assert_eq!(held[0].unlinked, ["a", "b"]);
        let listed = usage.unlinked_limit_hits(None, 10).unwrap();
        assert_eq!(
            listed,
            [UnlinkedHit {
                window: "five_hour".into(),
                ts: 1_000,
                resets_at: hit(1_000).resets_at
            }],
            "once"
        );
        assert!(
            usage
                .unlinked_limit_hits(Some(1_000), 10)
                .unwrap()
                .is_empty()
        );
        // A record says whose it was: linked again, listed no more.
        assert_eq!(
            usage
                .relink_limit_hits(&[("b".to_owned(), five, hit(1_000))])
                .unwrap(),
            1
        );
        assert_eq!(usage.limit_hit_holders(five, &hit(1_000)).unwrap(), ["b"]);
        assert!(usage.unlinked_limit_hits(None, 10).unwrap().is_empty());
        assert_eq!(count(storage.raw_conn()), before);
    }

    /// The Usage page's 30 s stall: the hits linked to no Account are
    /// read by their indexes (never every reading once per hit), and the
    /// page lists exactly what it listed without them.
    #[test]
    fn hits_linked_to_no_account_are_read_by_index_with_the_same_answer() {
        let storage = Storage::open_in_memory().unwrap();
        let usage = storage.usage();
        let five = WindowKind::FiveHour;
        let week = WindowKind::Weekly { anchor_ms: None };
        let mut readings = Vec::new();
        let mut hits = Vec::new();
        for i in 0..400_i64 {
            let ts = 1_000_000 + i * 60_000;
            readings.push((
                format!("f{}", i % 5),
                five,
                hit(ts),
                UsageSource::Statusline,
            ));
            readings.push((
                format!("f{}", i % 5),
                week,
                hit(ts),
                UsageSource::Statusline,
            ));
            if i % 7 == 0 {
                // A hit two folders hold, unlinked (and one also read
                // linked elsewhere: not listed).
                let at = ts + 17;
                for folder in ["h1", "h2"] {
                    readings.push((folder.to_owned(), five, hit(at), UsageSource::ApiRetry));
                    hits.push((folder.to_owned(), five, hit(at)));
                }
                if i % 21 == 0 {
                    readings.push(("seen".to_owned(), five, hit(at), UsageSource::Statusline));
                }
            }
        }
        usage.insert_sourced_samples(&readings).unwrap();
        assert!(usage.unlink_limit_hits(&hits, 42).unwrap() > 0);
        let conn = storage.raw_conn();
        let plan: Vec<String> = conn
            .prepare(
                "EXPLAIN QUERY PLAN SELECT DISTINCT q.window, q.ts, q.resets_at FROM quota_samples q
                 JOIN quota_sample_sources s
                   ON s.account = q.account AND s.window = q.window AND s.ts = q.ts
                 WHERE q.unlinked_at IS NOT NULL AND s.source = 'api_retry' AND q.ts < 9
                   AND NOT EXISTS (SELECT 1 FROM quota_samples o
                     WHERE o.window = q.window AND o.ts = q.ts AND o.resets_at IS q.resets_at
                       AND o.unlinked_at IS NULL)
                 ORDER BY q.ts DESC, q.window LIMIT 21",
            )
            .unwrap()
            .query_map([], |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(
            plan.iter()
                .any(|step| step.contains("idx_quota_samples_unlinked")),
            "{plan:?}"
        );
        assert!(
            plan.iter()
                .any(|step| step.contains("idx_quota_samples_window_ts")),
            "{plan:?}"
        );
        assert!(
            !plan.iter().any(|step| step.starts_with("SCAN")),
            "{plan:?}"
        );
        let pages = |usage: &UsageRepo<'_>| {
            let mut all = Vec::new();
            let mut before = None;
            loop {
                let page = usage.unlinked_limit_hits(before, 10).unwrap();
                let Some(last) = page.last() else { break };
                before = Some(last.ts);
                all.extend(page);
            }
            all
        };
        let indexed = pages(&usage);
        assert_eq!(
            indexed.len(),
            58 - 20,
            "each hit once; those read linked too left out"
        );
        conn.execute_batch(
            "DROP INDEX idx_quota_samples_unlinked; DROP INDEX idx_quota_samples_window_ts;",
        )
        .unwrap();
        assert_eq!(
            pages(&usage),
            indexed,
            "the same answer as before the indexes"
        );
    }

    /// J26 (H51): V61 only adds a column, safe to run again over itself.
    #[test]
    fn v61_is_safe_to_run_again() {
        let storage = Storage::open_in_memory().unwrap();
        storage
            .usage()
            .insert_sourced_samples(&[(
                "a".into(),
                WindowKind::FiveHour,
                hit(1_000),
                UsageSource::ApiRetry,
            )])
            .unwrap();
        let conn = storage.raw_conn();
        let v61 = "ALTER TABLE quota_samples ADD COLUMN unlinked_at INTEGER;";
        assert!(crate::storage::migrate::add_columns_if_missing(conn, v61).unwrap());
        crate::storage::migrate::run(conn, v61).unwrap();
        let columns: i64 = conn
            .query_row(
                "SELECT count(*) FROM pragma_table_info('quota_samples') WHERE name = 'unlinked_at'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(columns, 1);
        let rows: i64 = conn
            .query_row(
                "SELECT count(*) FROM quota_samples WHERE unlinked_at IS NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(rows, 1, "the reading kept, linked");
    }
}
