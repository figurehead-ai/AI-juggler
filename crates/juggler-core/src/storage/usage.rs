//! Usage event & quota sample store (AJ-E606, deep/09 §Q8 schema):
//! append-only `usage_events` + `quota_samples` (+ the §Q8
//! `reset_queue` for AJ-E611), with `UNIQUE(account, msg_uuid)`
//! dedupe so resumed transcript files can never double-count, and (0.3.8)
//! one row per keyed call across accounts: a conversation copied into
//! another account's folder by other means (a Dev build's switch, a
//! folder copied by hand, another Mac) repeats the vendor's own call keys,
//! and the call was billed once. The
//! engine's maths (§Q3) lives in [`crate::quota`] as pure functions;
//! THIS module only persists and fetches.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, params};

use super::write_transaction;
use crate::error::CoreError;
use crate::model::{Confidence, TokenCounts};
use crate::quota::{QuotaSample, UsageEvent, UsageSource, WindowKind};

mod cost_pages;
pub use cost_pages::CostDay;
mod detail;
pub use detail::RepriceCursor;
mod hits;
use detail::{Details, EVENT_COLUMNS, event_row};
pub use hits::{HitHolders, HitMove, HitRow, UnlinkedHit};
mod owners;
use owners::{Owners, Rows, SessionKey};

/// One window's readings, oldest first, each with its source (`None`:
/// stored before sources were kept).
pub type SourcedSamples = Vec<(QuotaSample, Option<UsageSource>)>;

/// AJ-E3210 (v55): which of a folder's readings a display takes, by the
/// Account each was read under (`quota_samples.signed_in_as`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignedInAs<'a> {
    /// Every reading (what reads the folder as a whole).
    Any,
    /// The folder's own: those read under its Account (`None`: it has
    /// none), and those read before readings were tagged.
    Own(Option<&'a str>),
    /// Only those read under this Account (another Account's App on the
    /// folder).
    Only(&'a str),
}

impl SignedInAs<'_> {
    /// The filter, on `g` with the mode at `?4` and the Account at `?5`:
    /// `g` is `quota_sample_sign_ins`, joined on the reading's key.
    ///
    /// 0.5.5 J26 (D-171): never a reading linked to no Account
    /// (`unlinked_at`): it shows on no card, runway, notice or answer.
    const CLAUSE: &'static str = "q.unlinked_at IS NULL AND (?4 = 0 OR (?4 = 1 AND (g.signed_in_as IS NULL OR g.signed_in_as IS ?5)) OR (?4 = 2 AND g.signed_in_as IS ?5))";

    fn params(self) -> (i64, Option<String>) {
        match self {
            Self::Any => (0, None),
            Self::Own(own) => (1, own.map(str::to_owned)),
            Self::Only(tag) => (2, Some(tag.to_owned())),
        }
    }
}

/// A reading `q`, with its source `s` and the Account it was read under
/// `g` (AJ-E3210), for a query's `FROM`.
const READINGS: &str = "quota_samples q
     LEFT JOIN quota_sample_sources s
       ON s.account = q.account AND s.window = q.window AND s.ts = q.ts
     LEFT JOIN quota_sample_sign_ins g
       ON g.account = q.account AND g.window = q.window AND g.ts = q.ts";

/// AJ-E3210: readings that carry the Account they were read under
/// ([`UsageRepo::insert_signed_samples`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignedSamples {
    /// `(folder, window, sample, source, Account)`.
    pub windows: Vec<(String, WindowKind, QuotaSample, UsageSource, Option<String>)>,
    /// `(folder, model, sample, source, Account)`.
    pub model_weeks: Vec<(String, String, QuotaSample, UsageSource, Option<String>)>,
}

/// Append-only usage store over an open connection (single writer,
/// like every storage repo).
pub struct UsageRepo<'a> {
    conn: &'a Connection,
}

/// A stored row as the readings it stands for (V50): a held reading is
/// its first point, carrying the span it held ([`QuotaSample::held_until`],
/// for the runway's pace), and its last; every other reader sees the two
/// points it always saw at a run's ends.
pub(crate) fn run_points(
    sample: QuotaSample,
    last_seen: Option<i64>,
) -> impl Iterator<Item = QuotaSample> {
    let held = last_seen.filter(|at| *at > sample.ts);
    let first = QuotaSample {
        held_until: held,
        ..sample
    };
    let last = held.map(|ts| QuotaSample {
        ts,
        held_until: None,
        ..sample
    });
    std::iter::once(first).chain(last)
}

impl UsageRepo<'_> {
    /// Wraps an open connection.
    pub fn new(conn: &Connection) -> UsageRepo<'_> {
        UsageRepo { conn }
    }

    /// Appends events in ONE transaction (see [`Self::store_events`]).
    /// Returns how many rows were NEWLY inserted (the ingest counters'
    /// honest denominator).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; the
    /// transaction rolls back atomically.
    pub fn insert_events(&self, events: &[UsageEvent]) -> Result<usize, CoreError> {
        Ok(self
            .store_events(events)?
            .into_iter()
            .filter(|stored| stored.new)
            .count())
    }

    /// Stores events in ONE transaction, keyed `UNIQUE(account,
    /// msg_uuid)`. A new key inserts. A key already stored keeps the larger
    /// figure of each class: one response can reach the store over two tail
    /// passes (its first lines in one, a later block with the final output
    /// in the next), and the first figure must not stand. A re-read of the
    /// same lines changes nothing. Says, per event, whether it was new and
    /// what it added.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; the
    /// transaction rolls back atomically.
    pub fn store_events(&self, events: &[UsageEvent]) -> Result<Vec<Stored>, CoreError> {
        let tx = write_transaction(self.conn)?;
        let stored = store_in(&tx, events, Removed::default())?;
        tx.commit()?;
        Ok(stored)
    }

    /// Whether usage rows were written that the holders don't account for
    /// (a build without them wrote here): every transcript and rollout
    /// should be read again.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn derived_dirty(&self) -> Result<bool, CoreError> {
        self.conn
            .query_row("SELECT dirty FROM usage_derived WHERE id = 1", [], |row| {
                row.get::<_, i64>(0)
            })
            .optional()
            .map(|dirty| dirty.unwrap_or(0) != 0)
            .map_err(CoreError::Storage)
    }

    /// The accounts whose usage keys name their own session (their tool's
    /// adapter says so): no holders are kept for them, and any kept before
    /// go. An account that leaves the set has none, so the holders are
    /// marked dirty and everything is read again. Writes only when the set
    /// changed.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn set_unshared_accounts(&self, accounts: &BTreeSet<String>) -> Result<(), CoreError> {
        let now: BTreeSet<String> = self
            .conn
            .prepare("SELECT account FROM usage_unshared")?
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<_, _>>()?;
        if &now == accounts {
            return Ok(());
        }
        let tx = write_transaction(self.conn)?;
        if now.iter().any(|account| !accounts.contains(account)) {
            tx.execute("UPDATE usage_derived SET dirty = 1 WHERE id = 1", [])?;
        }
        tx.execute("DELETE FROM usage_unshared", [])?;
        for account in accounts {
            tx.execute(
                "INSERT INTO usage_unshared (account) VALUES (?1)",
                params![account],
            )?;
            tx.execute(
                "DELETE FROM usage_holds WHERE account = ?1",
                params![account],
            )?;
            tx.execute(
                "DELETE FROM usage_spans WHERE account = ?1",
                params![account],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// 0.3.8: before everything is read again, the sessions' standings go
    /// and are counted afresh from the holders as they're needed: a
    /// standing kept by an older build counted only its own account's
    /// sessions as sharing a message.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn forget_standings(&self) -> Result<(), CoreError> {
        self.conn
            .execute("DELETE FROM usage_spans", [])
            .map(|_| ())
            .map_err(CoreError::Storage)
    }

    /// 0.3.8: settles every keyed call that more than one account holds,
    /// so its one row is the keeper's: what a re-read of the files on disk
    /// doesn't reach (a copy whose file is gone). Returns how many calls
    /// it settled.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; nothing changes
    /// then.
    pub fn settle_copies(&self) -> Result<usize, CoreError> {
        let tx = write_transaction(self.conn)?;
        let keys: Vec<String> = tx
            .prepare(
                "SELECT DISTINCT m.key FROM usage_holds a JOIN usage_keys m ON m.id = a.msg
                 WHERE EXISTS (SELECT 1 FROM usage_holds b
                     WHERE b.msg = a.msg AND b.account <> a.account)",
            )?
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<_, _>>()?;
        let mut count = keys.len();
        let mut owners = Owners::new(&tx)?;
        owners.keys.extend(keys);
        owners.finish()?;
        // Unshared accounts keep no holders: their copies are found by key
        // among themselves, and the row stored first stays.
        let copies: Vec<(String, String)> = tx
            .prepare(
                "SELECT msg_uuid, source FROM usage_events
                 WHERE msg_uuid IS NOT NULL
                   AND account IN (SELECT account FROM usage_unshared)
                 GROUP BY msg_uuid, source HAVING COUNT(*) > 1",
            )?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        count += copies.len();
        let mut rows = Rows::new(&tx)?;
        for (key, source) in copies {
            let (account, session): (String, Option<String>) = tx.query_row(
                "SELECT account, session FROM usage_events
                 WHERE msg_uuid = ?1 AND source = ?2
                   AND account IN (SELECT account FROM usage_unshared)
                 ORDER BY id LIMIT 1",
                params![key, source],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            let Some(session) = session else {
                continue; // no session to keep it on: left as it is
            };
            let first = (account, session);
            let accounts: BTreeSet<String> = tx
                .prepare(
                    "SELECT account FROM usage_events
                     WHERE msg_uuid = ?1 AND source = ?2
                       AND account IN (SELECT account FROM usage_unshared)",
                )?
                .query_map(params![key, source], |row| row.get::<_, String>(0))?
                .collect::<Result<_, _>>()?;
            rows.give(&key, &accounts, &first)?;
        }
        drop(rows);
        tx.commit()?;
        Ok(count)
    }

    /// Marks the holders whole again (after reading everything again).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn clear_derived_dirty(&self) -> Result<(), CoreError> {
        self.conn
            .execute("UPDATE usage_derived SET dirty = 0 WHERE id = 1", [])
            .map(|_| ())
            .map_err(CoreError::Storage)
    }

    /// [`Self::delete_session_events`] and then [`Self::store_events`],
    /// in ONE transaction: the re-read replaces a session's rows, or
    /// nothing changes.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; nothing is
    /// deleted or stored then.
    pub fn replace_session_events(
        &self,
        sessions: &[(String, UsageSource, String)],
        events: &[UsageEvent],
    ) -> Result<Vec<Stored>, CoreError> {
        let tx = write_transaction(self.conn)?;
        let (_, removed) = delete_in(&tx, sessions)?;
        let stored = store_in(&tx, events, removed)?;
        tx.commit()?;
        Ok(stored)
    }

    /// Appends quota samples in ONE transaction (`INSERT OR REPLACE` on
    /// the sample key, as [`Self::insert_sample`]).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn insert_samples(
        &self,
        samples: &[(String, WindowKind, QuotaSample)],
    ) -> Result<(), CoreError> {
        let tx = write_transaction(self.conn)?;
        for (account, kind, sample) in samples {
            UsageRepo { conn: &tx }.insert_sample(account, *kind, sample)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Deletes the stored events of these `(account, source, session)`
    /// triples, in ONE transaction: the one-time re-read that replaces
    /// rows counted wrongly before (0.0.13: Claude content blocks keyed
    /// per line, Codex's nested token classes). Only the pipeline calls
    /// it, for sessions whose files it is reading again in the same pass.
    /// Returns how many rows went.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; the
    /// transaction rolls back atomically.
    pub fn delete_session_events(
        &self,
        sessions: &[(String, UsageSource, String)],
    ) -> Result<usize, CoreError> {
        let tx = write_transaction(self.conn)?;
        let (deleted, removed) = delete_in(&tx, sessions)?;
        store_in(&tx, &[], removed)?;
        tx.commit()?;
        Ok(deleted)
    }

    /// P21's leftovers: a Codex compaction row (`…/compacted/…`) that an
    /// older build stored for another thread's model call, in a session
    /// whose rollout is gone (so no re-read replaces it). One goes only
    /// when its tokens equal, class by class, a stored record's
    /// (`thread/turn/response`): that record is the call, counted where it
    /// was written. A gone file's other rows stay, as they always do, and
    /// a session in `present` is never touched. Returns how many went.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; nothing is
    /// deleted then.
    pub fn forget_duplicated_compactions(
        &self,
        account: &str,
        present: &BTreeSet<String>,
    ) -> Result<usize, CoreError> {
        let tx = write_transaction(self.conn)?;
        let candidates = {
            let mut find = tx.prepare(
                "SELECT e.id, e.session, e.msg_uuid FROM usage_events e
                 WHERE e.account = ?1 AND e.session IS NOT NULL
                   AND e.msg_uuid LIKE '%/compacted/%'
                   AND EXISTS (SELECT 1 FROM usage_events r
                       WHERE r.account = e.account AND r.msg_uuid IS NOT NULL
                         AND r.msg_uuid NOT LIKE '%/compacted/%'
                         AND r.input = e.input AND r.output = e.output
                         AND r.cache_r = e.cache_r AND r.cache_w = e.cache_w
                         AND r.reasoning = e.reasoning)",
            )?;
            find.query_map(params![account], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?
        };
        let mut gone = 0;
        for (id, session, key) in candidates {
            if present.contains(&session) {
                continue;
            }
            gone += tx.execute("DELETE FROM usage_events WHERE id = ?1", params![id])?;
            tx.execute(
                "DELETE FROM usage_detail WHERE account = ?1 AND msg_uuid = ?2",
                params![account, key],
            )?;
            tx.execute(
                "DELETE FROM usage_holds WHERE account = ?1
                   AND msg = (SELECT id FROM usage_keys WHERE key = ?2)
                   AND session = (SELECT id FROM usage_keys WHERE key = ?3)",
                params![account, key, session],
            )?;
        }
        tx.commit()?;
        Ok(gone)
    }

    /// Every event for one account since `since_ms` (the window fold
    /// fetches a 7 d tail; older rows are audit, never maths).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn events_for_account(
        &self,
        account: &str,
        since_ms: i64,
    ) -> Result<Vec<UsageEvent>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {EVENT_COLUMNS} WHERE e.account = ?1 AND e.ts >= ?2 ORDER BY e.ts"
        ))?;
        let rows = stmt.query_map(params![account, since_ms], event_row)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// Appends one vendor quota sample (`INSERT OR REPLACE` on the
    /// `(account, window, ts)` primary key — re-reads of the same
    /// instant are idempotent).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn insert_sample(
        &self,
        account: &str,
        kind: WindowKind,
        sample: &QuotaSample,
    ) -> Result<(), CoreError> {
        self.insert_named_sample(account, kind.as_str(), sample)
    }

    /// [`Self::insert_sample`] under a stored window name (an all-models
    /// window's, or a model's own week's).
    fn insert_named_sample(
        &self,
        account: &str,
        window: &str,
        sample: &QuotaSample,
    ) -> Result<(), CoreError> {
        self.put_sample(account, window, sample, None, None)
    }

    /// One reading stored (V50): the same as the newest stored one for
    /// this window (value, reset, confidence and source) and not older
    /// only moves that run's `last_seen`; anything else is a row of its
    /// own (`INSERT OR REPLACE` on the key: reading an instant again
    /// changes nothing).
    ///
    /// AJ-E3210 (v55): `signed_in_as`, the Account it was read under; a run
    /// goes on only within one Account's readings.
    fn put_sample(
        &self,
        account: &str,
        window: &str,
        sample: &QuotaSample,
        source: Option<UsageSource>,
        signed_in_as: Option<&str>,
    ) -> Result<(), CoreError> {
        let newest = self
            .conn
            .query_row(
                &format!(
                    "SELECT q.ts, q.used_pct, q.resets_at, q.confidence, s.source,
                            COALESCE(q.last_seen, q.ts)
                     FROM {READINGS}
                     WHERE q.account = ?1 AND q.window = ?2 AND g.signed_in_as IS ?3
                       AND q.unlinked_at IS NULL
                     ORDER BY q.ts DESC LIMIT 1"
                ),
                params![account, window, signed_in_as],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, f64>(1)?,
                        row.get::<_, Option<i64>>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, i64>(5)?,
                    ))
                },
            )
            .optional()?;
        // The same reading, read again within the held gap of the run's
        // last read: still that run. After an idle spell it starts afresh.
        let run = newest.and_then(|(ts, used, resets, confidence, said, last)| {
            (ts < sample.ts
                && sample.ts - last <= crate::quota::HELD_GAP_MS
                && used.to_bits() == sample.used_pct.to_bits()
                && resets == sample.resets_at
                && confidence == confidence_name(sample.confidence)
                && said.as_deref() == source.map(UsageSource::as_str))
            .then_some(ts)
        });
        if let Some(ts) = run {
            self.conn.execute(
                "UPDATE quota_samples SET last_seen = MAX(COALESCE(last_seen, ts), ?4)
                 WHERE account = ?1 AND window = ?2 AND ts = ?3",
                params![account, window, ts, sample.ts],
            )?;
            return Ok(());
        }
        self.conn.execute(
            "INSERT OR REPLACE INTO quota_samples
                 (account, window, ts, used_pct, resets_at, confidence, last_seen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)",
            params![
                account,
                window,
                sample.ts,
                sample.used_pct,
                sample.resets_at,
                confidence_name(sample.confidence),
            ],
        )?;
        if let Some(signed_in_as) = signed_in_as {
            self.conn.execute(
                "INSERT OR REPLACE INTO quota_sample_sign_ins (account, window, ts, signed_in_as)
                 VALUES (?1, ?2, ?3, ?4)",
                params![account, window, sample.ts, signed_in_as],
            )?;
        } else {
            self.conn.execute(
                "DELETE FROM quota_sample_sign_ins WHERE account = ?1 AND window = ?2 AND ts = ?3",
                params![account, window, sample.ts],
            )?;
        }
        if let Some(source) = source {
            self.conn.execute(
                "INSERT OR REPLACE INTO quota_sample_sources (account, window, ts, source)
                 VALUES (?1, ?2, ?3, ?4)",
                params![account, window, sample.ts, source.as_str()],
            )?;
        }
        Ok(())
    }

    /// Appends vendor samples with where each came from, in ONE
    /// transaction (`INSERT OR REPLACE` on both rows: reading the same
    /// instant again changes nothing).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; the transaction
    /// rolls back atomically.
    pub fn insert_sourced_samples(
        &self,
        samples: &[(String, WindowKind, QuotaSample, UsageSource)],
    ) -> Result<(), CoreError> {
        let tx = write_transaction(self.conn)?;
        for (account, kind, sample, source) in samples {
            UsageRepo { conn: &tx }.insert_sourced(account, kind.as_str(), sample, *source)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Appends readings of weekly limits on one model only (`(account,
    /// model, sample, source)`), each under its model's own window name
    /// ([`crate::quota::model_week_window`]), in ONE transaction.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; the transaction
    /// rolls back atomically.
    pub fn insert_model_week_samples(
        &self,
        samples: &[(String, String, QuotaSample, UsageSource)],
    ) -> Result<(), CoreError> {
        if samples.is_empty() {
            return Ok(());
        }
        let tx = write_transaction(self.conn)?;
        for (account, model, sample, source) in samples {
            let window = crate::quota::model_week_window(model);
            UsageRepo { conn: &tx }.insert_sourced(account, &window, sample, *source)?;
        }
        tx.commit()?;
        Ok(())
    }

    fn insert_sourced(
        &self,
        account: &str,
        window: &str,
        sample: &QuotaSample,
        source: UsageSource,
    ) -> Result<(), CoreError> {
        self.put_sample(account, window, sample, Some(source), None)
    }

    /// AJ-E3210 (v55): [`Self::insert_sourced_samples`] and
    /// [`Self::insert_model_week_samples`] for readings that carry the
    /// Account they were read under, in ONE transaction: `windows` are
    /// `(folder, window, sample, source, Account)`, `model_weeks` `(folder,
    /// model, sample, source, Account)`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures; the transaction
    /// rolls back atomically.
    pub fn insert_signed_samples(&self, batch: &SignedSamples) -> Result<(), CoreError> {
        if batch.windows.is_empty() && batch.model_weeks.is_empty() {
            return Ok(());
        }
        let tx = write_transaction(self.conn)?;
        let repo = UsageRepo { conn: &tx };
        for (account, kind, sample, source, signed_in_as) in &batch.windows {
            repo.put_sample(
                account,
                kind.as_str(),
                sample,
                Some(*source),
                signed_in_as.as_deref(),
            )?;
        }
        for (account, model, sample, source, signed_in_as) in &batch.model_weeks {
            let window = crate::quota::model_week_window(model);
            repo.put_sample(
                account,
                &window,
                sample,
                Some(*source),
                signed_in_as.as_deref(),
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// AJ-E3210 (v55): the Accounts other than `own` that readings on folder
    /// `account` since `since_ms` were read under (an App on the folder
    /// signed in to another), sorted.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn other_sign_ins(
        &self,
        account: &str,
        own: Option<&str>,
        since_ms: i64,
    ) -> Result<Vec<String>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT g.signed_in_as FROM quota_sample_sign_ins g
             JOIN quota_samples q ON q.account = g.account AND q.window = g.window AND q.ts = g.ts
             WHERE g.account = ?1 AND g.ts >= ?2 AND g.signed_in_as IS NOT ?3
               AND q.unlinked_at IS NULL
             ORDER BY g.signed_in_as",
        )?;
        let rows = stmt.query_map(params![account, since_ms, own], |row| row.get(0))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// Every model's own weekly limit readings for one account, by model
    /// (sorted), each oldest first with its source.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn model_week_samples_for_account(
        &self,
        account: &str,
    ) -> Result<Vec<(String, SourcedSamples)>, CoreError> {
        self.model_week_samples_as(account, SignedInAs::Any)
    }

    /// [`Self::model_week_samples_for_account`], only the readings `who`
    /// takes (AJ-E3210).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn model_week_samples_as(
        &self,
        account: &str,
        who: SignedInAs<'_>,
    ) -> Result<Vec<(String, SourcedSamples)>, CoreError> {
        let prefix = crate::quota::MODEL_WEEK_PREFIX;
        let mut stmt = self.conn.prepare(&format!(
            "SELECT q.window, q.ts, q.used_pct, q.resets_at, q.confidence, s.source, q.last_seen
             FROM {READINGS}
             WHERE q.account = ?1 AND substr(q.window, 1, ?2) = ?3 AND {}
             ORDER BY q.window, q.ts",
            SignedInAs::CLAUSE
        ))?;
        let prefix_len = i64::try_from(prefix.len()).unwrap_or(i64::MAX);
        let (mode, tag) = who.params();
        let rows = stmt.query_map(params![account, prefix_len, prefix, mode, tag], |row| {
            Ok((
                row.get::<_, String>(0)?,
                QuotaSample {
                    ts: row.get(1)?,
                    used_pct: row.get(2)?,
                    resets_at: row.get(3)?,
                    confidence: parse_confidence(&row.get::<_, String>(4)?),
                    held_until: None,
                },
                row.get::<_, Option<String>>(5)?
                    .as_deref()
                    .and_then(UsageSource::parse),
                row.get::<_, Option<i64>>(6)?,
            ))
        })?;
        let mut out: Vec<(String, SourcedSamples)> = Vec::new();
        for row in rows {
            let (window, sample, source, last_seen) = row?;
            let Some(model) = window.strip_prefix(prefix).map(str::to_owned) else {
                continue;
            };
            let points = run_points(sample, last_seen).map(|point| (point, source));
            match out.last_mut() {
                Some((last, samples)) if *last == model => samples.extend(points),
                _ => out.push((model, points.collect())),
            }
        }
        Ok(out)
    }

    /// [`Self::sourced_samples_for_account`] from `since_ms` on, with the
    /// newest one before it (what an older reading said): the rc6 walk's
    /// Codex window had 338 915 samples, every one read on each alerts
    /// pass under the storage lock. Through the key's index, so only the
    /// span is read.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn sourced_samples_since(
        &self,
        account: &str,
        kind: WindowKind,
        since_ms: i64,
    ) -> Result<Vec<(QuotaSample, Option<UsageSource>)>, CoreError> {
        self.sourced_samples_since_as(account, kind, since_ms, SignedInAs::Any)
    }

    /// [`Self::sourced_samples_since`], only the readings `who` takes
    /// (AJ-E3210): a folder's own display reads its own Account's, another
    /// Account's display on it only that Account's.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn sourced_samples_since_as(
        &self,
        account: &str,
        kind: WindowKind,
        since_ms: i64,
        who: SignedInAs<'_>,
    ) -> Result<Vec<(QuotaSample, Option<UsageSource>)>, CoreError> {
        self.window_since_as(account, kind.as_str(), since_ms, who)
    }

    /// AJ-E827: [`Self::model_week_samples_as`] from `since_ms` on, with
    /// each model's newest reading before it, as
    /// [`Self::sourced_samples_since_as`] reads a window: every use reads
    /// a model's current week or its newest reading, and three months of
    /// them (13,000 a model) were read on every alerts tick under the
    /// storage lock.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn model_week_samples_since_as(
        &self,
        account: &str,
        since_ms: i64,
        who: SignedInAs<'_>,
    ) -> Result<Vec<(String, SourcedSamples)>, CoreError> {
        let prefix = crate::quota::MODEL_WEEK_PREFIX;
        let prefix_len = i64::try_from(prefix.len()).unwrap_or(i64::MAX);
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT window FROM quota_samples
             WHERE account = ?1 AND substr(window, 1, ?2) = ?3 ORDER BY window",
        )?;
        let windows = stmt
            .query_map(params![account, prefix_len, prefix], |row| {
                row.get::<_, String>(0)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Vec::new();
        for window in windows {
            let rows = self.window_since_as(account, &window, since_ms, who)?;
            if let Some(model) = window.strip_prefix(prefix)
                && !rows.is_empty()
            {
                out.push((model.to_owned(), rows));
            }
        }
        Ok(out)
    }

    /// One stored window's readings from `since_ms` on, with the newest
    /// before it, only those `who` takes.
    fn window_since_as(
        &self,
        account: &str,
        window: &str,
        since_ms: i64,
        who: SignedInAs<'_>,
    ) -> Result<Vec<(QuotaSample, Option<UsageSource>)>, CoreError> {
        let clause = SignedInAs::CLAUSE;
        let mut stmt = self.conn.prepare(&format!(
            "SELECT q.ts, q.used_pct, q.resets_at, q.confidence, s.source, q.last_seen
             FROM {READINGS}
             WHERE q.account = ?1 AND q.window = ?2 AND {clause}
               AND q.ts >= COALESCE(
                 (SELECT MAX(q.ts) FROM quota_samples q
                   LEFT JOIN quota_sample_sign_ins g
                     ON g.account = q.account AND g.window = q.window AND g.ts = q.ts
                   WHERE q.account = ?1 AND q.window = ?2 AND q.ts < ?3 AND {clause}), ?3)
             ORDER BY q.ts",
        ))?;
        let (mode, tag) = who.params();
        let rows = stmt.query_map(params![account, window, since_ms, mode, tag], |row| {
            Ok((
                QuotaSample {
                    ts: row.get(0)?,
                    used_pct: row.get(1)?,
                    resets_at: row.get(2)?,
                    confidence: parse_confidence(&row.get::<_, String>(3)?),
                    held_until: None,
                },
                row.get::<_, Option<String>>(4)?
                    .as_deref()
                    .and_then(UsageSource::parse),
                row.get::<_, Option<i64>>(5)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (sample, source, last_seen) = row?;
            out.extend(run_points(sample, last_seen).map(|point| (point, source)));
        }
        Ok(out)
    }

    /// [`Self::sourced_samples_since`] without where each came from.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn samples_since(
        &self,
        account: &str,
        kind: WindowKind,
        since_ms: i64,
    ) -> Result<Vec<QuotaSample>, CoreError> {
        Ok(self
            .sourced_samples_since(account, kind, since_ms)?
            .into_iter()
            .map(|(sample, _)| sample)
            .collect())
    }

    /// [`Self::samples_for_account`] with each sample's source, oldest
    /// first (`None`: stored before sources were kept).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn sourced_samples_for_account(
        &self,
        account: &str,
        kind: WindowKind,
    ) -> Result<Vec<(QuotaSample, Option<UsageSource>)>, CoreError> {
        self.sourced_samples_since(account, kind, i64::MIN)
    }

    /// Every sample for one account and window (the §Q8 store keys
    /// `(account, window, ts)` — a five-hour sample must never pollute
    /// the weekly reading).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn samples_for_account(
        &self,
        account: &str,
        kind: WindowKind,
    ) -> Result<Vec<QuotaSample>, CoreError> {
        self.samples_since(account, kind, i64::MIN)
    }

    /// Events for one account inside `(lo, hi]` (the CSV export walks
    /// month windows through this — chunked reads, never a full-table
    /// materialisation; the `(account, ts)` index serves it).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn events_between(
        &self,
        account: &str,
        lo_ms: i64,
        hi_ms: i64,
    ) -> Result<Vec<UsageEvent>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {EVENT_COLUMNS} WHERE e.account = ?1 AND e.ts > ?2 AND e.ts <= ?3 ORDER BY e.ts"
        ))?;
        let rows = stmt.query_map(params![account, lo_ms, hi_ms], event_row)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// Every account id present in `usage_events` (the export's scope
    /// when no account is named).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn usage_accounts(&self) -> Result<Vec<String>, CoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT account FROM usage_events ORDER BY account")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// Upserts one user pricing override (same model + instant ⇒
    /// replace).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn pricing_override_upsert(
        &self,
        row: &crate::cost_ledger::LedgerPriceRow,
    ) -> Result<(), CoreError> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO pricing_overrides
                     (model, effective_from_ms, input_per_1k, output_per_1k,
                      cache_read_per_1k, cache_write_per_1k, source_url, captured)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    row.model,
                    row.effective_from_ms,
                    row.input_per_1k,
                    row.output_per_1k,
                    row.cache_read_per_1k,
                    row.cache_write_per_1k,
                    row.source_url,
                    row.captured,
                ],
            )
            .map(|_| ())
            .map_err(CoreError::Storage)
    }

    /// Deletes one override (exact model + instant).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn pricing_override_delete(
        &self,
        model: &str,
        effective_from_ms: i64,
    ) -> Result<(), CoreError> {
        self.conn
            .execute(
                "DELETE FROM pricing_overrides WHERE model = ?1 AND effective_from_ms = ?2",
                params![model, effective_from_ms],
            )
            .map(|_| ())
            .map_err(CoreError::Storage)
    }

    /// All user overrides.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn pricing_overrides(&self) -> Result<Vec<crate::cost_ledger::LedgerPriceRow>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT model, effective_from_ms, input_per_1k, output_per_1k,
                    cache_read_per_1k, cache_write_per_1k, source_url, captured
             FROM pricing_overrides ORDER BY model, effective_from_ms",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(crate::cost_ledger::LedgerPriceRow {
                model: row.get(0)?,
                effective_from_ms: row.get(1)?,
                input_per_1k: row.get(2)?,
                output_per_1k: row.get(3)?,
                cache_read_per_1k: row.get(4)?,
                cache_write_per_1k: row.get(5)?,
                // An override is one set of rates: no tiers.
                cache_write_1h_per_1k: None,
                long_context: None,
                fast: None,
                us_multiplier: None,
                source_url: row.get(6)?,
                captured: row.get(7)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// Queues a resume for an exhausted session (AJ-E611's reset
    /// queue; written by the alert FSM when it lands).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn queue_reset(
        &self,
        id: &str,
        session: &str,
        account: &str,
        resume_at_ms: i64,
    ) -> Result<(), CoreError> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO reset_queue (id, session, account, resume_at, state, created_at)
                 VALUES (?1, ?2, ?3, ?4, 'queued', ?5)",
                params![id, session, account, resume_at_ms, resume_at_ms],
            )
            .map(|_| ())
            .map_err(CoreError::Storage)
    }

    /// Queued resumes whose time has come, oldest first.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn pending_resumes(
        &self,
        now_ms: i64,
    ) -> Result<Vec<(String, String, String, i64)>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, session, account, resume_at FROM reset_queue
             WHERE state = 'queued' AND resume_at <= ?1
             ORDER BY resume_at",
        )?;
        let rows = stmt.query_map(params![now_ms], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// The reminders still to act on (0.3.2): queued ones, and due ones
    /// already notified, until the user opens or closes them; soonest
    /// first.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn open_reminders(&self) -> Result<Vec<(String, String, String, i64)>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, session, account, resume_at FROM reset_queue
             WHERE state IN ('queued', 'notified')
             ORDER BY resume_at",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// Advances a reset-queue row (`queued|notified|resumed|dismissed`).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn set_reset_state(&self, id: &str, state: &str) -> Result<(), CoreError> {
        self.conn
            .execute(
                "UPDATE reset_queue SET state = ?2 WHERE id = ?1",
                params![id, state],
            )
            .map(|_| ())
            .map_err(CoreError::Storage)
    }
}

/// Stable confidence names for storage.
/// What one stored event did: whether its key was new, and the tokens it
/// added (all of them when new; the increase when it raised a stored row;
/// none for a repeat).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Stored {
    /// The key was not stored before.
    pub new: bool,
    /// Tokens this write added to the store.
    pub added: TokenCounts,
}

fn as_sql(count: u64) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

fn from_sql(count: i64) -> u64 {
    u64::try_from(count).unwrap_or_default()
}

/// Tables derived from the transcripts and rollouts, kept outside the
/// numbered schema: reading the files again (the pipeline's re-read)
/// rebuilds them, so they need no migration of their own.
/// - `usage_holds` (V51): every session that offered each keyed message,
///   the message's key and the session's id each stored once in
///   `usage_keys` and referred to by number,
///   whichever one keeps it, in any account (0.3.8: a key is the vendor's
///   own id for one call, so the holders of a key across accounts are
///   copies of one call; the tools' keys never take each other's form).
/// - `usage_spans`: each session's standing under the shared-message rule
///   ([`Span`]).
/// - `usage_unshared`: accounts whose usage keys name their own session (a
///   tool's adapter says so): no holders are kept for them.
/// - `usage_derived`: one row, `dirty` once something wrote usage rows the
///   holders don't account for. A build that predates these tables (gone
///   back to, then forward again) does exactly that, and the triggers below
///   fire for it too, since they live in the file: a row inserted, or moved
///   to a session, that holds no holder row. This build records the holder
///   first, so its own writes never set it. The pipeline reads everything
///   again when it is set ([`UsageRepo::derived_dirty`]). The triggers are
///   dropped and made again at each open, so a change to them always
///   lands.
/// - `usage_detail` (0.3.7, the usage audit): each keyed call's facts
///   beyond its token classes ([`UsageDetail`]) and its list-price cost,
///   priced per call with the prices of `price_version`. Rows a build
///   without it wrote (or calls with no key) have none: they are priced
///   from their tokens at the standard rates, as before.
/// - `usage_pricing`: the prices every stored cost was last made with
///   ([`PricingCatalog::version`]); another means [`UsageRepo::reprice`]
///   prices them again.
/// - `quota_sample_sources`: where each `quota_samples` row came from (a
///   status line, a rollout, the tool's desktop app, its own cached
///   reading, a limit hit), keyed like the row. Kept beside the numbered
///   table, so no migration of its own; a row without one predates it.
pub(crate) const DERIVED: &str = "
CREATE TABLE IF NOT EXISTS quota_sample_sources (
    account TEXT NOT NULL,
    window TEXT NOT NULL,
    ts INTEGER NOT NULL,
    source TEXT NOT NULL,
    PRIMARY KEY (account, window, ts)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS usage_keys (
    id INTEGER PRIMARY KEY,
    key TEXT NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS usage_holds (
    account TEXT NOT NULL,
    msg INTEGER NOT NULL,
    session INTEGER NOT NULL,
    ts INTEGER NOT NULL,
    PRIMARY KEY (account, msg, session)
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS idx_usage_holds_session ON usage_holds(account, session, ts);
CREATE INDEX IF NOT EXISTS idx_usage_holds_msg ON usage_holds(msg);
CREATE TABLE IF NOT EXISTS usage_spans (
    account TEXT NOT NULL,
    session TEXT NOT NULL,
    first INTEGER NOT NULL,
    last INTEGER NOT NULL,
    own_start INTEGER,
    PRIMARY KEY (account, session)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS usage_unshared (
    account TEXT PRIMARY KEY
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS usage_derived (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    dirty INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS usage_detail (
    account TEXT NOT NULL,
    msg_uuid TEXT NOT NULL,
    cache_w_1h INTEGER NOT NULL DEFAULT 0,
    prompt_tokens INTEGER NOT NULL DEFAULT 0,
    speed TEXT,
    geo TEXT,
    kind TEXT NOT NULL DEFAULT 'main',
    root_session TEXT,
    usd REAL,
    price_version TEXT,
    PRIMARY KEY (account, msg_uuid)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS usage_pricing (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    version TEXT
);
INSERT OR IGNORE INTO usage_derived (id, dirty) VALUES (1, 0);
DROP TRIGGER IF EXISTS usage_events_unheld_insert;
CREATE TRIGGER usage_events_unheld_insert AFTER INSERT ON usage_events
WHEN NEW.msg_uuid IS NOT NULL AND NEW.session IS NOT NULL AND NOT EXISTS (
    SELECT 1 FROM usage_holds h
    WHERE h.account = NEW.account
      AND h.msg = (SELECT id FROM usage_keys WHERE key = NEW.msg_uuid)
      AND h.session = (SELECT id FROM usage_keys WHERE key = NEW.session))
  AND NOT EXISTS (SELECT 1 FROM usage_unshared u WHERE u.account = NEW.account)
BEGIN
    UPDATE usage_derived SET dirty = 1 WHERE id = 1;
END;
DROP TRIGGER IF EXISTS usage_events_unheld_move;
CREATE TRIGGER usage_events_unheld_move AFTER UPDATE OF session ON usage_events
WHEN NEW.msg_uuid IS NOT NULL AND NEW.session IS NOT NULL AND NOT EXISTS (
    SELECT 1 FROM usage_holds h
    WHERE h.account = NEW.account
      AND h.msg = (SELECT id FROM usage_keys WHERE key = NEW.msg_uuid)
      AND h.session = (SELECT id FROM usage_keys WHERE key = NEW.session))
  AND NOT EXISTS (SELECT 1 FROM usage_unshared u WHERE u.account = NEW.account)
BEGIN
    UPDATE usage_derived SET dirty = 1 WHERE id = 1;
END;
";

/// Makes the usage store's derived set ([`DERIVED`]) and the limit hits'
/// indexes ([`hits::HITS_DERIVED`]), on every open.
///
/// # Errors
///
/// SQLite failures.
pub(crate) fn make_derived(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(DERIVED)?;
    conn.execute_batch(hits::HITS_DERIVED)
}

/// V62 (0.5.7): the cost table's session days in order
/// ([`UsageRepo::cost_days_page`]), each event's UTC day (negated: newest
/// first), its session and its account. Without it every page, and the
/// page's count, read all of `usage_events` and sorted it, under the
/// storage lock: on a year of heavy use (1.3 M events) every command waited
/// about ten seconds after a start. An index only (about 1.5 s to build on
/// that store, no row rewritten); `IF NOT EXISTS`, since 0.5.7's
/// development builds made it on open.
pub(crate) const COST_INDEX: &str = "CREATE INDEX IF NOT EXISTS idx_usage_day_session
    ON usage_events(-(ts / 86400000), COALESCE(session, ''), account);";

/// Stores `events`, then settles what removing sessions left (see
/// [`Removed`]).
#[allow(clippy::too_many_lines)] // one pass: each call inserted or raised, its holders and detail kept
fn store_in(
    conn: &Connection,
    events: &[UsageEvent],
    removed: Removed,
) -> Result<Vec<Stored>, CoreError> {
    let mut stored = Vec::with_capacity(events.len());
    let mut owners = Owners::new(conn)?;
    let mut rows = Rows::new(conn)?;
    let unshared: BTreeSet<String> = conn
        .prepare("SELECT account FROM usage_unshared")?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<_, _>>()?;
    owners.recount.extend(removed.recheck);
    owners.keys.extend(removed.keys);
    let mut insert = conn.prepare(
        "INSERT OR IGNORE INTO usage_events
             (account, session, ts, model, input, output, cache_r, cache_w,
              reasoning, credits, usd_est, source, confidence, msg_uuid)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
    )?;
    let mut raise = conn.prepare(
        "UPDATE usage_events
         SET input = ?3, output = ?4, cache_r = ?5, cache_w = ?6, reasoning = ?7,
             model = COALESCE(model, ?8)
         WHERE account = ?1 AND msg_uuid = ?2",
    )?;
    let mut details = Details::new(conn)?;
    for event in events {
        let shared = !unshared.contains(&event.account);
        // 0.3.8: a key another account of the tool holds is the same call
        // (a copy of the conversation made by other means), so its row
        // is found there. A shared account's holders say where; the row is
        // settled onto one keeper below. An unshared account's keys name
        // their own thread, so a copy repeats the thread too: the account
        // that stored the call first keeps it.
        let known = match &event.msg_uuid {
            Some(key) => {
                let accounts = if shared {
                    owners.holding_accounts(key)?
                } else {
                    unshared.clone()
                };
                rows.find_among(key, event.source.as_str(), &event.account, &accounts)?
            }
            None => None,
        };
        if let (Some(key), Some(session)) = (&event.msg_uuid, &event.session)
            && shared
        {
            owners.offer(&event.account, key, session, event.ts)?;
        }
        let Some((row_account, was)) = known else {
            insert.execute(params![
                event.account,
                event.session,
                event.ts,
                event.model,
                as_sql(event.tokens.input),
                as_sql(event.tokens.output),
                as_sql(event.tokens.cache_read),
                as_sql(event.tokens.cache_write),
                as_sql(event.tokens.reasoning),
                event.credits,
                event.usd_est,
                event.source.as_str(),
                confidence_name(event.confidence),
                event.msg_uuid,
            ])?;
            details.keep(&event.account, event, event.tokens, event.model.as_deref())?;
            stored.push(Stored {
                new: true,
                added: event.tokens,
            });
            continue;
        };
        let now = TokenCounts {
            input: was.input.max(event.tokens.input),
            output: was.output.max(event.tokens.output),
            cache_read: was.cache_read.max(event.tokens.cache_read),
            cache_write: was.cache_write.max(event.tokens.cache_write),
            reasoning: was.reasoning.max(event.tokens.reasoning),
        };
        if now != was {
            raise.execute(params![
                row_account,
                event.msg_uuid,
                as_sql(now.input),
                as_sql(now.output),
                as_sql(now.cache_read),
                as_sql(now.cache_write),
                as_sql(now.reasoning),
                event.model,
            ])?;
        }
        details.keep(&row_account, event, now, event.model.as_deref())?;
        stored.push(Stored {
            new: false,
            added: TokenCounts {
                input: now.input - was.input,
                output: now.output - was.output,
                cache_read: now.cache_read - was.cache_read,
                cache_write: now.cache_write - was.cache_write,
                reasoning: now.reasoning - was.reasoning,
            },
        });
    }
    owners.finish()?;
    Ok(stored)
}

/// What removing sessions leaves to settle: sessions that shared messages
/// with them (their standing is counted again), and the shared messages
/// they held (kept, and given to the best holder left).
#[derive(Default)]
struct Removed {
    recheck: Vec<SessionKey>,
    keys: Vec<String>,
}

/// Deletes what the sessions offered, and their rows that no other session
/// holds; returns how many rows went. A row another session also holds
/// stays (an account's total never drops because one holder's file was
/// read again without it) and is settled again.
fn delete_in(
    conn: &Connection,
    sessions: &[(String, UsageSource, String)],
) -> Result<(usize, Removed), CoreError> {
    let mut shared = conn.prepare(
        "SELECT m.key, o.account, s.key FROM usage_holds h
           JOIN usage_holds o
             ON o.msg = h.msg AND (o.account <> h.account OR o.session <> h.session)
           JOIN usage_keys m ON m.id = h.msg
           JOIN usage_keys s ON s.id = o.session
         WHERE h.account = ?1 AND h.session = (SELECT id FROM usage_keys WHERE key = ?2)",
    )?;
    let mut forget = conn.prepare(
        "DELETE FROM usage_holds
             WHERE account = ?1 AND session = (SELECT id FROM usage_keys WHERE key = ?2)",
    )?;
    let mut forget_span =
        conn.prepare("DELETE FROM usage_spans WHERE account = ?1 AND session = ?2")?;
    let mut delete = conn.prepare(
        "DELETE FROM usage_events
         WHERE account = ?1 AND source = ?2 AND session = ?3 AND (msg_uuid IS NULL OR NOT EXISTS (
             SELECT 1 FROM usage_holds o
             WHERE o.msg = (SELECT id FROM usage_keys WHERE key = usage_events.msg_uuid)))",
    )?;
    // The same rows' details, first (they go with their rows).
    let mut delete_details = conn.prepare(
        "DELETE FROM usage_detail
         WHERE account = ?1 AND msg_uuid IN (
             SELECT e.msg_uuid FROM usage_events e
             WHERE e.account = ?1 AND e.source = ?2 AND e.session = ?3 AND e.msg_uuid IS NOT NULL
               AND NOT EXISTS (SELECT 1 FROM usage_holds o
                   WHERE o.msg = (SELECT id FROM usage_keys WHERE key = e.msg_uuid)))",
    )?;
    let mut deleted = 0;
    let mut recheck = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for (account, source, session) in sessions {
        let pairs = shared
            .query_map(params![account, session], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    (row.get::<_, String>(1)?, row.get::<_, String>(2)?),
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (key, other) in pairs {
            keys.insert(key);
            recheck.insert(other);
        }
        forget.execute(params![account, session])?;
        forget_span.execute(params![account, session])?;
        delete_details.execute(params![account, source.as_str(), session])?;
        deleted += delete.execute(params![account, source.as_str(), session])?;
    }
    for (account, _, session) in sessions {
        recheck.remove(&(account.clone(), session.clone()));
    }
    Ok((
        deleted,
        Removed {
            recheck: recheck.into_iter().collect(),
            keys: keys.into_iter().collect(),
        },
    ))
}

fn confidence_name(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::Measured => "measured",
        Confidence::Computed => "computed",
        Confidence::Estimated => "estimated",
    }
}

/// Parses a stored confidence name; unknown values degrade to the
/// honest default (Estimated — never overstate trust).
fn parse_confidence(value: &str) -> Confidence {
    match value {
        "measured" => Confidence::Measured,
        "computed" => Confidence::Computed,
        _ => Confidence::Estimated,
    }
}

/// The settings key holding one account's user-confirmed cap.
#[must_use]
pub fn cap_settings_key(account: &str, kind: WindowKind) -> String {
    format!("quota_cap:{account}:{}", kind.as_str())
}

/// The settings key holding one account's weekly phase anchor (`ZCode`
/// purchase instant), when the user confirmed one.
#[must_use]
pub fn anchor_settings_key(account: &str) -> String {
    format!("quota_anchor:{account}")
}

// Window-name constants are the storage vocabulary; keep them pinned
// to WindowKind::as_str at the type level via tests.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_names_match_kind_vocabulary() {
        // The quota_samples.window vocabulary IS WindowKind::as_str.
        assert_eq!("five_hour", WindowKind::FiveHour.as_str());
        assert_eq!("weekly", WindowKind::Weekly { anchor_ms: None }.as_str());
    }

    #[test]
    fn settings_keys_are_stable_and_scoped() {
        assert_eq!(
            cap_settings_key("acc-1", WindowKind::FiveHour),
            "quota_cap:acc-1:five_hour"
        );
        assert_eq!(anchor_settings_key("acc-1"), "quota_anchor:acc-1");
    }

    #[test]
    fn a_sample_keeps_where_it_came_from_and_reading_it_again_changes_nothing() {
        let storage = crate::storage::Storage::open_in_memory().unwrap();
        let usage = storage.usage();
        let sample = |ts: i64| QuotaSample {
            ts,
            used_pct: 40.0,
            resets_at: None,
            confidence: Confidence::Measured,
            held_until: None,
        };
        // One from before sources were kept.
        usage
            .insert_sample("acc", WindowKind::FiveHour, &sample(1))
            .unwrap();
        let batch = vec![
            (
                "acc".to_owned(),
                WindowKind::FiveHour,
                sample(2),
                UsageSource::DesktopApp,
            ),
            (
                "acc".to_owned(),
                WindowKind::Weekly { anchor_ms: None },
                sample(2),
                UsageSource::UsageCache,
            ),
        ];
        usage.insert_sourced_samples(&batch).unwrap();
        usage.insert_sourced_samples(&batch).unwrap();
        let five = usage
            .sourced_samples_for_account("acc", WindowKind::FiveHour)
            .unwrap();
        assert_eq!(
            five.iter().map(|(s, src)| (s.ts, *src)).collect::<Vec<_>>(),
            vec![(1, None), (2, Some(UsageSource::DesktopApp))]
        );
        let week = usage
            .sourced_samples_for_account("acc", WindowKind::Weekly { anchor_ms: None })
            .unwrap();
        assert_eq!(week.len(), 1);
        assert_eq!(week[0].1, Some(UsageSource::UsageCache));
        // The plain read sees the same rows.
        assert_eq!(
            usage
                .samples_for_account("acc", WindowKind::FiveHour)
                .unwrap()
                .len(),
            2
        );
    }

    /// V50: a reading repeated extends its run; a change, a source of
    /// its own or an older reading is a row of its own; every reader gives
    /// a run back as its first and last points.
    #[test]
    fn a_repeated_reading_is_one_row_read_back_as_its_first_and_last() {
        let storage = crate::storage::Storage::open_in_memory().unwrap();
        let usage = storage.usage();
        let at = |ts: i64, pct: f64| QuotaSample {
            ts,
            used_pct: pct,
            resets_at: Some(1_000),
            confidence: Confidence::Measured,
            held_until: None,
        };
        let put = |ts: i64, pct: f64, source: UsageSource| {
            usage
                .insert_sourced_samples(&[(
                    "acc".to_owned(),
                    WindowKind::FiveHour,
                    at(ts, pct),
                    source,
                )])
                .unwrap();
        };
        for ts in [10, 20, 30, 40] {
            put(ts, 5.0, UsageSource::Rollout);
        }
        put(50, 6.0, UsageSource::Rollout);
        put(60, 6.0, UsageSource::UsageCache);
        put(70, 6.0, UsageSource::UsageCache);
        let rows: i64 = storage
            .conn
            .query_row("SELECT count(*) FROM quota_samples", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 3, "a run of one reading is one row");
        let read: Vec<(i64, f64)> = usage
            .sourced_samples_for_account("acc", WindowKind::FiveHour)
            .unwrap()
            .iter()
            .map(|(sample, _)| (sample.ts, sample.used_pct))
            .collect();
        assert_eq!(
            read,
            [(10, 5.0), (40, 5.0), (50, 6.0), (60, 6.0), (70, 6.0)]
        );
        // The plain read and the span read give the same points.
        let plain: Vec<i64> = usage
            .samples_for_account("acc", WindowKind::FiveHour)
            .unwrap()
            .iter()
            .map(|sample| sample.ts)
            .collect();
        assert_eq!(plain, [10, 40, 50, 60, 70]);
        let span: Vec<i64> = usage
            .samples_since("acc", WindowKind::FiveHour, 35)
            .unwrap()
            .iter()
            .map(|sample| sample.ts)
            .collect();
        assert_eq!(
            span,
            [10, 40, 50, 60, 70],
            "the run that reaches into the span, whole"
        );
        // Reading the same instant again changes nothing.
        put(70, 6.0, UsageSource::UsageCache);
        assert_eq!(
            usage
                .samples_for_account("acc", WindowKind::FiveHour)
                .unwrap()
                .len(),
            5
        );
    }

    /// rc6 walk: the reading takes the span it needs and the newest
    /// sample before it, never every sample ever stored.
    #[test]
    fn samples_since_take_the_span_and_the_newest_one_before() {
        let storage = crate::storage::Storage::open_in_memory().unwrap();
        let usage = storage.usage();
        for ts in [10, 20, 30, 40, 50] {
            usage
                .insert_sample(
                    "acc",
                    WindowKind::FiveHour,
                    &QuotaSample {
                        ts,
                        used_pct: ts as f64,
                        resets_at: None,
                        confidence: Confidence::Measured,
                        held_until: None,
                    },
                )
                .unwrap();
        }
        let since = |at: i64| -> Vec<i64> {
            usage
                .sourced_samples_since("acc", WindowKind::FiveHour, at)
                .unwrap()
                .iter()
                .map(|(sample, _)| sample.ts)
                .collect()
        };
        assert_eq!(since(35), [30, 40, 50], "the span, and the one before it");
        assert_eq!(
            since(30),
            [20, 30, 40, 50],
            "the newest before the span's start, always"
        );
        assert_eq!(
            since(5),
            [10, 20, 30, 40, 50],
            "nothing before: from the first"
        );
        assert_eq!(since(60), [50], "nothing in the span: the newest alone");
        assert_eq!(
            usage
                .sourced_samples_since("other", WindowKind::FiveHour, 35)
                .unwrap()
                .len(),
            0
        );
    }

    /// A model's own week is a window of its own: its readings never mix
    /// with the all-models week's, and each model keeps its own.
    #[test]
    fn a_models_own_week_is_kept_apart_from_the_all_models_week() {
        let storage = crate::storage::Storage::open_in_memory().unwrap();
        let usage = storage.usage();
        let sample = |ts: i64, used_pct: f64| QuotaSample {
            ts,
            used_pct,
            resets_at: Some(ts + 1_000),
            confidence: Confidence::Measured,
            held_until: None,
        };
        let rows = vec![
            (
                "acc".to_owned(),
                "Fable".to_owned(),
                sample(1, 10.0),
                UsageSource::UsageCache,
            ),
            (
                "acc".to_owned(),
                "Fable".to_owned(),
                sample(2, 12.0),
                UsageSource::UsageCache,
            ),
            (
                "acc".to_owned(),
                "Opus".to_owned(),
                sample(2, 3.0),
                UsageSource::UsageCache,
            ),
            (
                "other".to_owned(),
                "Fable".to_owned(),
                sample(2, 90.0),
                UsageSource::UsageCache,
            ),
        ];
        usage.insert_model_week_samples(&rows).unwrap();
        usage.insert_model_week_samples(&rows).unwrap();
        let weeks = usage.model_week_samples_for_account("acc").unwrap();
        let shape: Vec<(&str, Vec<(i64, f64)>)> = weeks
            .iter()
            .map(|(model, samples)| {
                (
                    model.as_str(),
                    samples.iter().map(|(s, _)| (s.ts, s.used_pct)).collect(),
                )
            })
            .collect();
        assert_eq!(
            shape,
            [
                ("Fable", vec![(1, 10.0), (2, 12.0)]),
                ("Opus", vec![(2, 3.0)])
            ]
        );
        assert_eq!(weeks[0].1[0].1, Some(UsageSource::UsageCache));
        assert!(
            usage
                .samples_for_account("acc", WindowKind::Weekly { anchor_ms: None })
                .unwrap()
                .is_empty(),
            "never read as the all-models week"
        );
    }
}
