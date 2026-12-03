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

/// One limit hit to give back: the Account holding it wrongly, the one it
/// happened on (`None`: that one was removed, so it is no one's), and the
/// hit as its transcript records it.
pub type HitMove = (String, Option<String>, WindowKind, QuotaSample);

/// A hit's own row (`?1` window, `?2` instant, `?3` reset, `?4` the
/// transcript source): stored from its transcript at its instant, in its
/// window, with its reset.
const HIT_ROW: &str = "q.window = ?1 AND q.ts = ?2 AND q.resets_at IS ?3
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
    ) -> Result<Vec<Vec<String>>, CoreError> {
        let (Some(first), Some(last)) = (
            hits.iter().map(|(_, hit)| hit.ts).min(),
            hits.iter().map(|(_, hit)| hit.ts).max(),
        ) else {
            return Ok(Vec::new());
        };
        let mut stmt = self.conn.prepare(
            "SELECT q.account, q.window, q.ts, COALESCE(q.last_seen, q.ts), q.resets_at
             FROM quota_sample_sources s
             JOIN quota_samples q ON q.account = s.account AND q.window = s.window AND q.ts = s.ts
             WHERE s.source = ?1 AND q.ts <= ?3 AND COALESCE(q.last_seen, q.ts) >= ?2",
        )?;
        let rows: Vec<(String, String, i64, i64, Option<i64>)> = stmt
            .query_map(
                params![UsageSource::ApiRetry.as_str(), first, last],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )?
            .collect::<Result<_, _>>()?;
        Ok(hits
            .iter()
            .map(|(kind, hit)| {
                let mut holders: Vec<String> = rows
                    .iter()
                    .filter(|(_, window, from, to, resets)| {
                        window == kind.as_str()
                            && *resets == hit.resets_at
                            && (*from..=*to).contains(&hit.ts)
                    })
                    .map(|(account, ..)| account.clone())
                    .collect();
                holders.sort();
                holders.dedup();
                holders
            })
            .collect())
    }

    /// 0.5.5 J26: every limit hit more than one Account (folder) holds as
    /// a row of its own (a transcript seen in two folders, read in each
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
             WHERE s.source = ?1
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
        assert_eq!(
            usage
                .limit_hits_held(&[
                    (five, hit(1_000)),
                    (five, again),
                    (five, hit(30_000)),
                    (five, other_reset),
                    (WindowKind::Weekly { anchor_ms: None }, hit(1_000)),
                ])
                .unwrap(),
            [
                vec!["a".to_owned(), "b".to_owned()],
                vec!["a".to_owned()],
                Vec::new(),
                Vec::new(),
                Vec::new()
            ]
        );
        assert!(usage.limit_hits_held(&[]).unwrap().is_empty());
        let twice = usage.limit_hits_held_twice().unwrap();
        assert_eq!(twice.len(), 1, "{twice:?}");
        assert_eq!((twice[0].0, twice[0].1.ts), (five, 1_000));
        assert_eq!(twice[0].1.resets_at, hit(1_000).resets_at);
        assert_eq!(twice[0].2, ["a", "b"]);
    }
}
