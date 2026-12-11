//! ADR-0042 §8 (V60): Bot's reports and the observations Bot learns from.
//!
//! - **`bot_reports`**: one row per report window, from the moment its run
//!   starts (`writing`) to `posted`, `refused` (the gap line, §5.3) or
//!   `forgotten`. A report belongs to Bot's Reports topic, so Clear chat
//!   history takes it with the topic (`ON DELETE CASCADE`).
//! - **`world_observations`**: what the user did, typed and text-free
//!   (§7.1): ids, codes and numbers only, never words. On this Mac only:
//!   no copy AI Juggler keeps and no cloud backup holds them.
//!
//! **Clearing reaches them** (§8): a Forget empties the words and cites of
//! every report naming the subject (`forget_in`), Last messages off
//! deletes the reports that read agents' words
//! ([`BotReportsRepo::delete_with_agent_words`]), Forget what Bot learned
//! deletes every observation ([`ObservationsRepo::delete_all`]), and every
//! backup scrub empties both (`empty_in`).

use rusqlite::{Connection, OptionalExtension, Row, params};

use super::secure::{SecureHold, fold_wal};
use crate::error::CoreError;

/// V60: `bot_reports` and `world_observations` (ADR-0042 §8). Create-only,
/// every object `IF NOT EXISTS`: safe to run again by construction.
pub const MIGRATION: &str = "
CREATE TABLE IF NOT EXISTS bot_reports (
    id               TEXT PRIMARY KEY,
    conversation_id  TEXT NOT NULL REFERENCES chat_conversations(id) ON DELETE CASCADE,
    job_id           TEXT REFERENCES bot_jobs(id) ON DELETE SET NULL,
    trigger          TEXT NOT NULL,
    trigger_ids      TEXT NOT NULL DEFAULT '[]',
    window_start_ms  INTEGER NOT NULL,
    window_end_ms    INTEGER NOT NULL,
    state            TEXT NOT NULL CHECK (state IN ('writing', 'posted', 'refused', 'forgotten')),
    refusal          TEXT,
    needs            TEXT NOT NULL DEFAULT '[]',
    sentences        TEXT NOT NULL DEFAULT '[]',
    cites            TEXT NOT NULL DEFAULT '[]',
    digest_subject   TEXT,
    records_checked  INTEGER NOT NULL DEFAULT 0,
    engine           TEXT,
    prompt_version   INTEGER NOT NULL,
    prefs_rev        TEXT,
    has_agent_words  INTEGER NOT NULL DEFAULT 0,
    pinned           INTEGER NOT NULL DEFAULT 0,
    reaction         TEXT CHECK (reaction IS NULL OR reaction IN ('useful', 'not_useful')),
    seen_ms          INTEGER,
    opened_ms        INTEGER,
    created_ms       INTEGER NOT NULL,
    posted_ms        INTEGER,
    expires_ms       INTEGER,
    CHECK (length(CAST(sentences AS BLOB)) <= 8192),
    CHECK (length(CAST(needs AS BLOB)) <= 4096)
);
CREATE INDEX IF NOT EXISTS bot_reports_feed ON bot_reports(posted_ms) WHERE state = 'posted';
CREATE INDEX IF NOT EXISTS bot_reports_writing ON bot_reports(state) WHERE state = 'writing';
CREATE INDEX IF NOT EXISTS bot_reports_by_job ON bot_reports(job_id);

CREATE TABLE IF NOT EXISTS world_observations (
    seq          INTEGER PRIMARY KEY,
    at_ms        INTEGER NOT NULL,
    signal       TEXT NOT NULL,
    surface      TEXT NOT NULL,
    subject_kind TEXT NOT NULL,
    subject_id   TEXT NOT NULL CHECK (length(subject_id) <= 128),
    grp          TEXT,
    report_id    TEXT
);
CREATE INDEX IF NOT EXISTS world_observations_subject ON world_observations(subject_kind, subject_id);
CREATE INDEX IF NOT EXISTS world_observations_at ON world_observations(at_ms);
";

/// V66 (0.5.9, briefings §7): a report's groups, one a project (or App),
/// JSON: each group's key and label, code's verdict, its records'
/// numbers, its needs, and its measured progress with the source. A
/// columns-only step; an older report reads `[]` (one paragraph, as
/// before).
pub const V66: &str = "ALTER TABLE bot_reports ADD COLUMN groups TEXT NOT NULL DEFAULT '[]'
    CHECK (length(CAST(groups AS BLOB)) <= 8192);";

/// How long a posted report stays (unpinned).
pub const REPORT_KEEP_MS: i64 = 30 * 24 * 3_600_000;

/// How long an observation is kept (§7.1).
pub const OBSERVATION_KEEP_MS: i64 = 90 * 24 * 3_600_000;

/// The most observations kept (§7.1).
pub const OBSERVATIONS_MAX: i64 = 50_000;

/// The most rows one page of reports reads.
pub const REPORTS_PAGE_MAX: usize = 100;

/// §7.1's signals, the closed set.
pub const SIGNALS: &[&str] = &[
    "asked",
    "pinned",
    "unpinned",
    "opened",
    "dismissed",
    "useful",
    "not_useful",
    "more_like",
    "less_like",
    "wrong",
    "pref_saved",
    "pref_removed",
    "ignored",
    "unlearn",
];

/// Where an act happened (§8). 0.5.7: `rail` (a pin, or an open, in the
/// rail) and `goto` (Go to brought a session forward in its app).
pub const SURFACES: &[&str] = &[
    "feed",
    "report",
    "bot",
    "notification",
    "memory",
    "settings",
    "rail",
    "goto",
];

/// What an observation is about (§8).
pub const SUBJECT_KINDS: &[&str] = &[
    "session", "app", "project", "pool", "account", "task", "report", "group",
];

/// What fired a report (checked in Rust, §8).
pub const TRIGGERS: &[&str] = &["important", "scheduled", "progress", "returned"];

/// Why a report wasn't posted (§5.3).
pub const REFUSALS: &[&str] = &["check", "engine", "budget", "interrupted"];

/// A report about to be written.
#[derive(Clone, Debug, Default)]
pub struct NewReport<'a> {
    /// Its random id.
    pub id: &'a str,
    /// The Reports topic.
    pub conversation_id: &'a str,
    /// The run writing it, when one does.
    pub job_id: Option<&'a str>,
    /// One of [`TRIGGERS`].
    pub trigger: &'a str,
    /// What fired it, JSON (ids and codes).
    pub trigger_ids: &'a str,
    /// The window.
    pub window_start_ms: i64,
    /// Its end.
    pub window_end_ms: i64,
    /// The writer's prompt version.
    pub prompt_version: i64,
    /// Now.
    pub now_ms: i64,
}

/// A checked report, posted.
#[derive(Clone, Debug, Default)]
pub struct PostedReport<'a> {
    /// The code-written lines, JSON.
    pub needs: &'a str,
    /// The checked sentences with their refs, JSON.
    pub sentences: &'a str,
    /// Every cited record, JSON.
    pub cites: &'a str,
    /// The window's digest record.
    pub digest_subject: Option<&'a str>,
    /// Records read.
    pub records_checked: i64,
    /// The model id.
    pub engine: Option<&'a str>,
    /// The stated preferences it followed, hashed.
    pub prefs_rev: Option<&'a str>,
    /// It read agents' words.
    pub has_agent_words: bool,
    /// Its groups, JSON (V66); empty: `[]`.
    pub groups: &'a str,
    /// Now.
    pub now_ms: i64,
}

/// A report as stored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportRow {
    /// Its id.
    pub id: String,
    /// Its topic.
    pub conversation_id: String,
    /// The run that wrote it.
    pub job_id: Option<String>,
    /// What fired it.
    pub trigger: String,
    /// What fired it, JSON.
    pub trigger_ids: String,
    /// The window.
    pub window_start_ms: i64,
    /// Its end.
    pub window_end_ms: i64,
    /// `writing`, `posted`, `refused`, `forgotten`.
    pub state: String,
    /// Why it wasn't posted.
    pub refusal: Option<String>,
    /// The code-written lines, JSON.
    pub needs: String,
    /// The checked sentences, JSON.
    pub sentences: String,
    /// The cites, JSON.
    pub cites: String,
    /// The window's digest record.
    pub digest_subject: Option<String>,
    /// Records read.
    pub records_checked: i64,
    /// The model id.
    pub engine: Option<String>,
    /// The writer's prompt version.
    pub prompt_version: i64,
    /// The stated preferences it followed, hashed.
    pub prefs_rev: Option<String>,
    /// It read agents' words.
    pub has_agent_words: bool,
    /// Kept on top of the Bot reports filter.
    pub pinned: bool,
    /// `useful` or `not_useful`.
    pub reaction: Option<String>,
    /// First on screen 2 s or more.
    pub seen_ms: Option<i64>,
    /// First opened or reacted to.
    pub opened_ms: Option<i64>,
    /// Made.
    pub created_ms: i64,
    /// Posted.
    pub posted_ms: Option<i64>,
    /// When it goes (none while pinned).
    pub expires_ms: Option<i64>,
    /// Its groups, JSON (V66): `[]` for one written before them.
    pub groups: String,
}

const REPORT_COLUMNS: &str = "id, conversation_id, job_id, trigger, trigger_ids, window_start_ms,
    window_end_ms, state, refusal, needs, sentences, cites, digest_subject, records_checked,
    engine, prompt_version, prefs_rev, has_agent_words, pinned, reaction, seen_ms, opened_ms,
    created_ms, posted_ms, expires_ms, groups";

fn report_of(row: &Row<'_>) -> rusqlite::Result<ReportRow> {
    Ok(ReportRow {
        id: row.get(0)?,
        conversation_id: row.get(1)?,
        job_id: row.get(2)?,
        trigger: row.get(3)?,
        trigger_ids: row.get(4)?,
        window_start_ms: row.get(5)?,
        window_end_ms: row.get(6)?,
        state: row.get(7)?,
        refusal: row.get(8)?,
        needs: row.get(9)?,
        sentences: row.get(10)?,
        cites: row.get(11)?,
        digest_subject: row.get(12)?,
        records_checked: row.get(13)?,
        engine: row.get(14)?,
        prompt_version: row.get(15)?,
        prefs_rev: row.get(16)?,
        has_agent_words: row.get::<_, i64>(17)? != 0,
        pinned: row.get::<_, i64>(18)? != 0,
        reaction: row.get(19)?,
        seen_ms: row.get(20)?,
        opened_ms: row.get(21)?,
        created_ms: row.get(22)?,
        posted_ms: row.get(23)?,
        expires_ms: row.get(24)?,
        groups: row.get(25)?,
    })
}

fn refused(what: &'static str) -> CoreError {
    CoreError::Storage(rusqlite::Error::InvalidParameterName(what.to_owned()))
}

impl crate::storage::Storage {
    /// Bot's reports (ADR-0042 §8).
    #[must_use]
    pub fn bot_reports(&self) -> BotReportsRepo<'_> {
        BotReportsRepo { conn: &self.conn }
    }

    /// The observations Bot learns from (ADR-0042 §7.1).
    #[must_use]
    pub fn observations(&self) -> ObservationsRepo<'_> {
        ObservationsRepo { conn: &self.conn }
    }
}

/// Bot's reports.
pub struct BotReportsRepo<'a> {
    conn: &'a Connection,
}

impl BotReportsRepo<'_> {
    /// A report starts being written.
    ///
    /// # Errors
    ///
    /// An unknown trigger; a constraint (an unknown topic); storage.
    pub fn insert_writing(&self, report: &NewReport<'_>) -> Result<(), CoreError> {
        if !TRIGGERS.contains(&report.trigger) {
            return Err(refused("trigger"));
        }
        self.conn.execute(
            "INSERT INTO bot_reports (id, conversation_id, job_id, trigger, trigger_ids,
                window_start_ms, window_end_ms, state, prompt_version, created_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'writing', ?8, ?9)",
            params![
                report.id,
                report.conversation_id,
                report.job_id,
                report.trigger,
                report.trigger_ids,
                report.window_start_ms,
                report.window_end_ms,
                report.prompt_version,
                report.now_ms,
            ],
        )?;
        Ok(())
    }

    /// Ties the run writing it.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn set_job(&self, id: &str, job_id: &str) -> Result<(), CoreError> {
        self.conn.execute(
            "UPDATE bot_reports SET job_id = ?2 WHERE id = ?1",
            params![id, job_id],
        )?;
        Ok(())
    }

    /// A report that passed its check is posted; `false` when it isn't
    /// being written any more.
    ///
    /// # Errors
    ///
    /// A constraint (too long); storage.
    pub fn post(&self, id: &str, report: &PostedReport<'_>) -> Result<bool, CoreError> {
        let n = self.conn.execute(
            "UPDATE bot_reports SET state = 'posted', needs = ?2, sentences = ?3, cites = ?4,
                digest_subject = ?5, records_checked = ?6, engine = ?7, prefs_rev = ?8,
                has_agent_words = ?9, posted_ms = ?10, expires_ms = ?10 + ?11, groups = ?12
             WHERE id = ?1 AND state = 'writing'",
            params![
                id,
                report.needs,
                report.sentences,
                report.cites,
                report.digest_subject,
                report.records_checked,
                report.engine,
                report.prefs_rev,
                i64::from(report.has_agent_words),
                report.now_ms,
                REPORT_KEEP_MS,
                if report.groups.is_empty() {
                    "[]"
                } else {
                    report.groups
                },
            ],
        )?;
        Ok(n == 1)
    }

    /// A report that didn't pass (§5.3): nothing of its words is kept, only
    /// the code for the gap line. `false` when it isn't being written.
    ///
    /// # Errors
    ///
    /// An unknown code; storage.
    pub fn refuse(&self, id: &str, code: &str, now_ms: i64) -> Result<bool, CoreError> {
        if !REFUSALS.contains(&code) {
            return Err(refused("refusal"));
        }
        let n = self.conn.execute(
            "UPDATE bot_reports SET state = 'refused', refusal = ?2, needs = '[]',
                sentences = '[]', cites = '[]', groups = '[]', posted_ms = ?3, expires_ms = ?3 + ?4
             WHERE id = ?1 AND state = 'writing'",
            params![id, code, now_ms, REPORT_KEEP_MS],
        )?;
        Ok(n == 1)
    }

    /// One report.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn get(&self, id: &str) -> Result<Option<ReportRow>, CoreError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {REPORT_COLUMNS} FROM bot_reports WHERE id = ?1"),
                [id],
                report_of,
            )
            .optional()?)
    }

    /// The reports still being written (a restart ends them `interrupted`).
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn writing(&self) -> Result<Vec<ReportRow>, CoreError> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {REPORT_COLUMNS} FROM bot_reports WHERE state = 'writing' ORDER BY created_ms"
        ))?;
        let rows = stmt
            .query_map([], report_of)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// The feed's page: posted reports and gap lines, newest first, before
    /// `before` (`(posted_ms, id)`), not expired at `now_ms`. Pinned ones
    /// first when `before` is none.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn page(
        &self,
        before: Option<(i64, &str)>,
        now_ms: i64,
        limit: usize,
    ) -> Result<Vec<ReportRow>, CoreError> {
        let limit = i64::try_from(limit.min(REPORTS_PAGE_MAX)).unwrap_or(0);
        let (at, id) = before.unwrap_or((i64::MAX, ""));
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {REPORT_COLUMNS} FROM bot_reports
             WHERE state IN ('posted', 'refused')
               AND (expires_ms IS NULL OR expires_ms > ?1)
               AND (posted_ms < ?2 OR (posted_ms = ?2 AND id < ?3))
             ORDER BY posted_ms DESC, id DESC LIMIT ?4"
        ))?;
        let rows = stmt
            .query_map(params![now_ms, at, id, limit], report_of)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// Where the next report's window starts after a restart: the newest
    /// posted report's end, as what came after it was never shown. With
    /// none posted, the oldest refused report's start (a refused report
    /// shows a gap line, never its words, so its window still waits to be
    /// told); with neither, none.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn shown_until(&self) -> Result<Option<i64>, CoreError> {
        Ok(self.conn.query_row(
            "SELECT coalesce(
                 (SELECT max(window_end_ms) FROM bot_reports WHERE state = 'posted'),
                 (SELECT min(window_start_ms) FROM bot_reports WHERE state = 'refused'))",
            [],
            |row| row.get(0),
        )?)
    }

    /// Reports posted since `since_ms` (the daily cap).
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn posted_since(&self, since_ms: i64) -> Result<u32, CoreError> {
        let n: i64 = self.conn.query_row(
            "SELECT count(*) FROM bot_reports WHERE state = 'posted' AND posted_ms >= ?1",
            [since_ms],
            |row| row.get(0),
        )?;
        Ok(u32::try_from(n).unwrap_or(u32::MAX))
    }

    /// Useful or Not useful (one per report), or none; it counts as opened.
    ///
    /// # Errors
    ///
    /// An unknown reaction; storage.
    pub fn react(&self, id: &str, reaction: Option<&str>, now_ms: i64) -> Result<bool, CoreError> {
        if reaction.is_some_and(|r| r != "useful" && r != "not_useful") {
            return Err(refused("reaction"));
        }
        let n = self.conn.execute(
            "UPDATE bot_reports SET reaction = ?2, opened_ms = coalesce(opened_ms, ?3)
             WHERE id = ?1 AND state = 'posted'",
            params![id, reaction, now_ms],
        )?;
        Ok(n == 1)
    }

    /// Pinned (kept without expiry) or not (30 days from posting again).
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn set_pinned(&self, id: &str, pinned: bool, now_ms: i64) -> Result<bool, CoreError> {
        let n = self.conn.execute(
            "UPDATE bot_reports SET pinned = ?2,
                expires_ms = CASE WHEN ?2 = 1 THEN NULL ELSE posted_ms + ?3 END,
                opened_ms = coalesce(opened_ms, ?4)
             WHERE id = ?1 AND state = 'posted'",
            params![id, i64::from(pinned), REPORT_KEEP_MS, now_ms],
        )?;
        Ok(n == 1)
    }

    /// On screen 2 s or more (the first time).
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn mark_seen(&self, id: &str, now_ms: i64) -> Result<bool, CoreError> {
        let n = self.conn.execute(
            "UPDATE bot_reports SET seen_ms = ?2 WHERE id = ?1 AND seen_ms IS NULL",
            params![id, now_ms],
        )?;
        Ok(n == 1)
    }

    /// A cite or the report opened (the first time).
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn mark_opened(&self, id: &str, now_ms: i64) -> Result<bool, CoreError> {
        let n = self.conn.execute(
            "UPDATE bot_reports SET opened_ms = ?2 WHERE id = ?1 AND opened_ms IS NULL",
            params![id, now_ms],
        )?;
        Ok(n == 1)
    }

    /// Posted reports seen before `seen_before_ms` and never opened or
    /// reacted to: the derivation's `ignored` (§7.1).
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn ignored(&self, seen_before_ms: i64) -> Result<Vec<ReportRow>, CoreError> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {REPORT_COLUMNS} FROM bot_reports
             WHERE state = 'posted' AND seen_ms IS NOT NULL AND seen_ms < ?1
               AND opened_ms IS NULL AND reaction IS NULL"
        ))?;
        let rows = stmt
            .query_map([seen_before_ms], report_of)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// Removes expired reports (maintenance). How many.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn prune(&self, now_ms: i64) -> Result<usize, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        Ok(self.conn.execute(
            "DELETE FROM bot_reports WHERE expires_ms IS NOT NULL AND expires_ms <= ?1",
            [now_ms],
        )?)
    }

    /// Last messages off (§8): the reports that read agents' words go.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn delete_with_agent_words(&self) -> Result<usize, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        Ok(self
            .conn
            .execute("DELETE FROM bot_reports WHERE has_agent_words = 1", [])?)
    }

    /// A Forget (§8): every report whose words or cites name one of `ids`
    /// keeps none of them and is hidden. How many.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn forget(&self, ids: &[&str]) -> Result<usize, CoreError> {
        super::secure::forget_held(self.conn, ids, forget_in)
    }
}

/// One observation (§7.1): codes and ids, never words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Observation {
    /// Its place (0 for a new one).
    pub seq: i64,
    /// When.
    pub at_ms: i64,
    /// One of [`SIGNALS`].
    pub signal: String,
    /// One of [`SURFACES`].
    pub surface: String,
    /// One of [`SUBJECT_KINDS`].
    pub subject_kind: String,
    /// An id or a group code (at most 128 bytes, code-like).
    pub subject_id: String,
    /// The feed group the act was about.
    pub grp: Option<String>,
    /// The report it was about.
    pub report_id: Option<String>,
}

fn observation_of(row: &Row<'_>) -> rusqlite::Result<Observation> {
    Ok(Observation {
        seq: row.get(0)?,
        at_ms: row.get(1)?,
        signal: row.get(2)?,
        surface: row.get(3)?,
        subject_kind: row.get(4)?,
        subject_id: row.get(5)?,
        grp: row.get(6)?,
        report_id: row.get(7)?,
    })
}

/// An id or a code: no spaces, no words (an id may hold `:`, `-`, `_`,
/// `.`, `/` and `@`).
fn id_like(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_' | '.' | '/' | '@'))
}

/// The observations Bot learns from.
pub struct ObservationsRepo<'a> {
    conn: &'a Connection,
}

impl ObservationsRepo<'_> {
    /// Appends one: its signal, surface and subject kind from the closed
    /// sets, its ids code-like. Its place.
    ///
    /// # Errors
    ///
    /// A value outside its set (`signal`, `surface`, `subject_kind`,
    /// `subject_id`, `grp`, `report_id`); storage.
    pub fn append(&self, obs: &Observation) -> Result<i64, CoreError> {
        if !SIGNALS.contains(&obs.signal.as_str()) {
            return Err(refused("signal"));
        }
        if !SURFACES.contains(&obs.surface.as_str()) {
            return Err(refused("surface"));
        }
        if !SUBJECT_KINDS.contains(&obs.subject_kind.as_str()) {
            return Err(refused("subject_kind"));
        }
        if !id_like(&obs.subject_id) {
            return Err(refused("subject_id"));
        }
        if obs.grp.as_deref().is_some_and(|g| !id_like(g)) {
            return Err(refused("grp"));
        }
        if obs.report_id.as_deref().is_some_and(|r| !id_like(r)) {
            return Err(refused("report_id"));
        }
        self.conn.execute(
            "INSERT INTO world_observations (at_ms, signal, surface, subject_kind, subject_id,
                grp, report_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                obs.at_ms,
                obs.signal,
                obs.surface,
                obs.subject_kind,
                obs.subject_id,
                obs.grp,
                obs.report_id,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Every observation at or after `since_ms`, oldest first, at most
    /// `limit`.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn since(&self, since_ms: i64, limit: usize) -> Result<Vec<Observation>, CoreError> {
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut stmt = self.conn.prepare_cached(
            "SELECT seq, at_ms, signal, surface, subject_kind, subject_id, grp, report_id
             FROM world_observations WHERE at_ms >= ?1 ORDER BY at_ms, seq LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![since_ms, limit], observation_of)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// How many are kept.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn count(&self) -> Result<i64, CoreError> {
        Ok(self
            .conn
            .query_row("SELECT count(*) FROM world_observations", [], |row| {
                row.get(0)
            })?)
    }

    /// Maintenance: the ones older than 90 days, then the oldest past
    /// 50,000. How many went.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn prune(&self, now_ms: i64) -> Result<usize, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        let old = self.conn.execute(
            "DELETE FROM world_observations WHERE at_ms < ?1",
            [now_ms - OBSERVATION_KEEP_MS],
        )?;
        let over = self.conn.execute(
            "DELETE FROM world_observations WHERE seq IN (
                 SELECT seq FROM world_observations ORDER BY at_ms DESC, seq DESC
                 LIMIT -1 OFFSET ?1)",
            [OBSERVATIONS_MAX],
        )?;
        Ok(old + over)
    }

    /// The observations naming one subject go (one item's Forget, an
    /// entity's forget), with `secure_delete` on. How many.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn delete_subject(&self, kind: &str, id: &str) -> Result<usize, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        Ok(self.conn.execute(
            "DELETE FROM world_observations WHERE subject_kind = ?1 AND subject_id = ?2
                 AND signal != 'unlearn'",
            params![kind, id],
        )?)
    }

    /// Forget what Bot learned (§7.5): every observation, with
    /// `secure_delete` on, then the WAL folded. How many; whether the
    /// WAL folded.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn delete_all(&self) -> Result<(usize, bool), CoreError> {
        let n = {
            let _hold = SecureHold::on(self.conn)?;
            self.conn.execute("DELETE FROM world_observations", [])?
        };
        Ok((n, fold_wal(self.conn)?))
    }
}

/// Whether V60's tables are in `conn` (an older snapshot has none).
///
/// # Errors
///
/// Storage.
pub(crate) fn installed(conn: &Connection) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare_cached(
        "SELECT name FROM sqlite_master WHERE type = 'table'
             AND name IN ('bot_reports', 'world_observations')",
    )?;
    let names = stmt.query_map([], |row| row.get::<_, String>(0))?;
    Ok(names.filter_map(Result::ok).count() == 2)
}

/// Empties both tables (every copy AI Juggler keeps, and the cloud copy:
/// reports go as conversations do; observations stay on this Mac, §7.5).
///
/// # Errors
///
/// Storage.
pub(crate) fn empty_in(conn: &Connection) -> rusqlite::Result<()> {
    if installed(conn)? {
        conn.execute_batch("DELETE FROM bot_reports; DELETE FROM world_observations;")?;
    }
    Ok(())
}

/// A Forget inside the caller's transaction (§8): every report whose
/// needs, sentences or cites name one of `ids` keeps none of its words and
/// is hidden (`forgotten`). How many.
///
/// # Errors
///
/// Storage.
pub(crate) fn forget_in(tx: &Connection, ids: &[&str]) -> rusqlite::Result<usize> {
    const FORGET: &str = "UPDATE bot_reports SET needs = '[]', sentences = '[]', cites = '[]',
            groups = '[]', state = 'forgotten'
         WHERE cites LIKE ?1 OR sentences LIKE ?1 OR needs LIKE ?1 OR trigger_ids LIKE ?1
            OR groups LIKE ?1";
    // A copy made before V66 (a backup scrubbed of its tombstones) has no
    // groups to clear.
    const FORGET_V60: &str = "UPDATE bot_reports SET needs = '[]', sentences = '[]', cites = '[]',
            state = 'forgotten'
         WHERE cites LIKE ?1 OR sentences LIKE ?1 OR needs LIKE ?1 OR trigger_ids LIKE ?1";
    if !installed(tx)? {
        return Ok(0);
    }
    let grouped: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('bot_reports') WHERE name = 'groups')",
        [],
        |row| row.get(0),
    )?;
    let forget = if grouped { FORGET } else { FORGET_V60 };
    // Each id as it appears inside the JSON columns: quoted.
    ids.iter()
        .filter(|id| !id.is_empty())
        .map(|id| format!("%{}%", serde_json::to_string(id).unwrap_or_default()))
        .try_fold(0, |n, needle| Ok(n + tx.execute(forget, [&needle])?))
}

#[cfg(test)]
#[path = "reports_tests.rs"]
pub(crate) mod tests;
