//! ADR-0040 §6.1 (AJ-E3836, D-162): Bot's runs and their steps. **Every
//! run is a `bot_jobs` row**, foreground turns and sub-agents included:
//! one model for the live step list, history, resume and "Checked against
//! N". A step is appended as it ends and never rewritten; only the text a
//! resume needs (each step's `summary`, the run's `scratchpad`) is emptied
//! when the run ends.
//!
//! - **Bounds:** at most [`STEPS_MAX`] steps a job; the oldest ended
//!   background jobs beyond [`BACKGROUND_KEPT`] are removed by the
//!   scheduler's upkeep ([`BotJobsRepo::prune_background`]); turn and sub
//!   rows go with their turn (`ON DELETE CASCADE`).
//! - **Clearing and forgetting** reach them with the turns: a cleared
//!   conversation cascades; Last messages off deletes the runs that read
//!   agents' words ([`BotJobsRepo::delete_with_agent_words`]); a Forget
//!   empties the text of every run naming the subject
//!   ([`BotJobsRepo::forget`]).

use rusqlite::{Connection, OptionalExtension, Row, params};

use super::secure::SecureHold;
use crate::error::CoreError;

/// V59: `bot_jobs` and `bot_job_steps` (ADR-0040 §6.1); safe to run again.
pub const MIGRATION: &str = "
CREATE TABLE IF NOT EXISTS bot_jobs (
    id               TEXT PRIMARY KEY,
    kind             TEXT NOT NULL CHECK (kind IN ('turn', 'sub', 'background')),
    parent_id        TEXT REFERENCES bot_jobs(id) ON DELETE CASCADE,
    conversation_id  TEXT NOT NULL REFERENCES chat_conversations(id) ON DELETE CASCADE,
    turn_id          TEXT REFERENCES chat_turns(id) ON DELETE CASCADE,
    state            TEXT NOT NULL CHECK (state IN ('queued', 'running', 'paused', 'done',
                                                    'failed', 'stopped', 'interrupted')),
    goal             TEXT NOT NULL,
    refs             TEXT NOT NULL DEFAULT '[]',
    issued           TEXT NOT NULL DEFAULT '[]',
    scratchpad       TEXT NOT NULL DEFAULT '[]',
    model            TEXT,
    budget           TEXT NOT NULL,
    used_steps       INTEGER NOT NULL DEFAULT 0,
    used_tools       INTEGER NOT NULL DEFAULT 0,
    used_tokens      INTEGER NOT NULL DEFAULT 0,
    used_ms          INTEGER NOT NULL DEFAULT 0,
    records_checked  INTEGER NOT NULL DEFAULT 0,
    schedule_id      TEXT,
    result           TEXT,
    outcome          TEXT,
    has_agent_words  INTEGER NOT NULL DEFAULT 0,
    created_ms       INTEGER NOT NULL,
    updated_ms       INTEGER NOT NULL,
    ended_ms         INTEGER,
    CHECK (length(CAST(scratchpad AS BLOB)) <= 8192)
);
CREATE INDEX IF NOT EXISTS bot_jobs_live ON bot_jobs(state)
    WHERE state IN ('queued', 'running', 'paused');
CREATE INDEX IF NOT EXISTS bot_jobs_by_conversation ON bot_jobs(conversation_id, created_ms);
CREATE INDEX IF NOT EXISTS bot_jobs_by_turn ON bot_jobs(turn_id);

CREATE TABLE IF NOT EXISTS bot_job_steps (
    job_id      TEXT NOT NULL REFERENCES bot_jobs(id) ON DELETE CASCADE,
    seq         INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('model', 'tool', 'sub', 'note', 'answer', 'wait', 'stop')),
    at_ms       INTEGER NOT NULL,
    ms          INTEGER NOT NULL DEFAULT 0,
    tool        TEXT,
    args        TEXT,
    outcome     TEXT NOT NULL,
    refs        TEXT NOT NULL DEFAULT '[]',
    count       INTEGER,
    summary     TEXT,
    tokens_in   INTEGER,
    tokens_out  INTEGER,
    untrusted   INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (job_id, seq),
    CHECK (args IS NULL OR length(CAST(args AS BLOB)) <= 2048),
    CHECK (summary IS NULL OR length(CAST(summary AS BLOB)) <= 2048)
) WITHOUT ROWID;
CREATE TRIGGER IF NOT EXISTS bot_job_steps_frozen BEFORE UPDATE ON bot_job_steps
WHEN new.job_id IS NOT old.job_id OR new.seq IS NOT old.seq OR new.kind IS NOT old.kind
  OR new.tool IS NOT old.tool OR new.outcome IS NOT old.outcome OR new.refs IS NOT old.refs
  OR (new.args IS NOT old.args AND new.args IS NOT NULL)
  OR (new.summary IS NOT old.summary AND new.summary IS NOT NULL)
BEGIN
    SELECT RAISE(ABORT, 'bot_job_steps: a step is appended, and its text only emptied');
END;
";

/// The most steps one job keeps (a background job's 200 model steps and
/// their calls).
pub const STEPS_MAX: u32 = 400;

/// The most ended background jobs kept.
pub const BACKGROUND_KEPT: usize = 50;

/// The most steps one page reads.
pub const STEPS_PAGE: u32 = 100;

const JOB_COLUMNS: &str = "id, kind, parent_id, conversation_id, turn_id, state, goal, refs,
    issued, scratchpad, model, budget, used_steps, used_tools, used_tokens, used_ms,
    records_checked, schedule_id, result, outcome, has_agent_words, created_ms, updated_ms,
    ended_ms";

const STEP_COLUMNS: &str = "job_id, seq, kind, at_ms, ms, tool, args, outcome, refs, count, summary, tokens_in, tokens_out, untrusted";

/// A run as stored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BotJobRow {
    /// Its random id.
    pub id: String,
    /// `turn`, `sub` or `background`.
    pub kind: String,
    /// The run that started it (a sub-agent's).
    pub parent_id: Option<String>,
    /// Its topic.
    pub conversation_id: String,
    /// The turn it answers or posts to.
    pub turn_id: Option<String>,
    /// `queued`, `running`, `paused`, `done`, `failed`, `stopped`,
    /// `interrupted`.
    pub state: String,
    /// The user's words (masked) or a sub-agent's task.
    pub goal: String,
    /// The question's refs, JSON.
    pub refs: String,
    /// The run's ref table, JSON (ids only).
    pub issued: String,
    /// The plan and notes, JSON; emptied when the run ends.
    pub scratchpad: String,
    /// The pinned model.
    pub model: Option<String>,
    /// The budget row's limits, JSON.
    pub budget: String,
    /// Model steps used.
    pub used_steps: i64,
    /// Tool calls used.
    pub used_tools: i64,
    /// Tokens used.
    pub used_tokens: i64,
    /// Work milliseconds used.
    pub used_ms: i64,
    /// Distinct records read.
    pub records_checked: i64,
    /// The schedule driving a background job's slices.
    pub schedule_id: Option<String>,
    /// The shown answer, JSON.
    pub result: Option<String>,
    /// How it ended.
    pub outcome: Option<String>,
    /// It read agents' words.
    pub has_agent_words: bool,
    /// When it was made.
    pub created_ms: i64,
    /// When it last changed.
    pub updated_ms: i64,
    /// When it ended.
    pub ended_ms: Option<i64>,
}

/// A new run.
#[derive(Clone, Debug, Default)]
pub struct NewBotJob<'a> {
    /// Its id.
    pub id: &'a str,
    /// `turn`, `sub` or `background`.
    pub kind: &'a str,
    /// Its parent run.
    pub parent_id: Option<&'a str>,
    /// Its topic.
    pub conversation_id: &'a str,
    /// The turn it answers.
    pub turn_id: Option<&'a str>,
    /// Its first state.
    pub state: &'a str,
    /// Its goal (at most 600 characters).
    pub goal: &'a str,
    /// Its refs, JSON.
    pub refs: &'a str,
    /// Its pinned model.
    pub model: Option<&'a str>,
    /// Its budget, JSON.
    pub budget: &'a str,
    /// Now.
    pub now_ms: i64,
}

/// A run's progress after a step.
#[derive(Clone, Debug, Default)]
pub struct BotJobProgress<'a> {
    /// Its state now.
    pub state: &'a str,
    /// Its ref table, JSON.
    pub issued: &'a str,
    /// Its scratchpad, JSON (at most 8 KB).
    pub scratchpad: &'a str,
    /// Model steps used.
    pub used_steps: i64,
    /// Tool calls used.
    pub used_tools: i64,
    /// Tokens used.
    pub used_tokens: i64,
    /// Work milliseconds used.
    pub used_ms: i64,
    /// Distinct records read.
    pub records_checked: i64,
    /// It read agents' words.
    pub has_agent_words: bool,
    /// Now.
    pub now_ms: i64,
}

/// A step as stored (and as appended).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BotStepRow {
    /// Its run.
    pub job_id: String,
    /// Its place, from 1.
    pub seq: i64,
    /// `model`, `tool`, `sub`, `note`, `answer`, `wait` or `stop`.
    pub kind: String,
    /// When it ended.
    pub at_ms: i64,
    /// How long it took.
    pub ms: i64,
    /// A tool's name.
    pub tool: Option<String>,
    /// Its arguments, masked (at most 2 KB).
    pub args: Option<String>,
    /// How it ended.
    pub outcome: String,
    /// Its handles, JSON.
    pub refs: String,
    /// Records it returned.
    pub count: Option<i64>,
    /// Its code-written summary (at most 2 KB); emptied when the run ends.
    pub summary: Option<String>,
    /// Tokens read.
    pub tokens_in: Option<i64>,
    /// Tokens written.
    pub tokens_out: Option<i64>,
    /// It read agent-written text.
    pub untrusted: bool,
}

impl crate::storage::Storage {
    /// Bot's runs and their steps (schema v59, AJ-E3836, ADR-0040 §6.1).
    #[must_use]
    pub fn bot_jobs(&self) -> BotJobsRepo<'_> {
        BotJobsRepo::new(&self.conn)
    }
}

/// The `bot_jobs` and `bot_job_steps` repository. 0.5.6: every question is
/// a run and its goal, arguments and summaries are the user's words, so
/// every write runs inside a `SecureHold` as the memory store's do: a
/// row a later update or a forget replaces is freed zeroed, never left in
/// the file for a forget to miss.
pub struct BotJobsRepo<'a> {
    conn: &'a Connection,
}

fn job_of(row: &Row<'_>) -> rusqlite::Result<BotJobRow> {
    Ok(BotJobRow {
        id: row.get(0)?,
        kind: row.get(1)?,
        parent_id: row.get(2)?,
        conversation_id: row.get(3)?,
        turn_id: row.get(4)?,
        state: row.get(5)?,
        goal: row.get(6)?,
        refs: row.get(7)?,
        issued: row.get(8)?,
        scratchpad: row.get(9)?,
        model: row.get(10)?,
        budget: row.get(11)?,
        used_steps: row.get(12)?,
        used_tools: row.get(13)?,
        used_tokens: row.get(14)?,
        used_ms: row.get(15)?,
        records_checked: row.get(16)?,
        schedule_id: row.get(17)?,
        result: row.get(18)?,
        outcome: row.get(19)?,
        has_agent_words: row.get::<_, i64>(20)? != 0,
        created_ms: row.get(21)?,
        updated_ms: row.get(22)?,
        ended_ms: row.get(23)?,
    })
}

fn step_of(row: &Row<'_>) -> rusqlite::Result<BotStepRow> {
    Ok(BotStepRow {
        job_id: row.get(0)?,
        seq: row.get(1)?,
        kind: row.get(2)?,
        at_ms: row.get(3)?,
        ms: row.get(4)?,
        tool: row.get(5)?,
        args: row.get(6)?,
        outcome: row.get(7)?,
        refs: row.get(8)?,
        count: row.get(9)?,
        summary: row.get(10)?,
        tokens_in: row.get(11)?,
        tokens_out: row.get(12)?,
        untrusted: row.get::<_, i64>(13)? != 0,
    })
}

impl<'a> BotJobsRepo<'a> {
    /// The repository over `conn`.
    #[must_use]
    pub const fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Adds a run.
    ///
    /// # Errors
    ///
    /// A constraint (an unknown topic or turn, a bad kind); storage.
    pub fn insert(&self, job: &NewBotJob<'_>) -> Result<(), CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        self.conn.execute(
            "INSERT INTO bot_jobs (id, kind, parent_id, conversation_id, turn_id, state, goal, refs,
                model, budget, created_ms, updated_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
            params![
                job.id,
                job.kind,
                job.parent_id,
                job.conversation_id,
                job.turn_id,
                job.state,
                job.goal,
                job.refs,
                job.model,
                job.budget,
                job.now_ms
            ],
        )?;
        Ok(())
    }

    /// One run.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn get(&self, id: &str) -> Result<Option<BotJobRow>, CoreError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {JOB_COLUMNS} FROM bot_jobs WHERE id = ?1"),
                [id],
                job_of,
            )
            .optional()?)
    }

    /// A run's progress after a step; whether it was found live (an ended
    /// run, a job stopped while its slice ran, is never written again).
    ///
    /// # Errors
    ///
    /// A scratchpad over 8 KB; storage.
    pub fn progress(&self, id: &str, now: &BotJobProgress<'_>) -> Result<bool, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        Ok(self.conn.execute(
            "UPDATE bot_jobs SET state = ?2, issued = ?3, scratchpad = ?4, used_steps = ?5,
                used_tools = ?6, used_tokens = ?7, used_ms = ?8, records_checked = ?9,
                has_agent_words = max(has_agent_words, ?10), updated_ms = ?11
             WHERE id = ?1 AND ended_ms IS NULL",
            params![
                id,
                now.state,
                now.issued,
                now.scratchpad,
                now.used_steps,
                now.used_tools,
                now.used_tokens,
                now.used_ms,
                now.records_checked,
                i64::from(now.has_agent_words),
                now.now_ms
            ],
        )? > 0)
    }

    /// Links a run to the turn it answers (made once the answer is kept).
    ///
    /// # Errors
    ///
    /// An unknown turn; storage.
    pub fn set_turn(&self, id: &str, turn_id: &str) -> Result<(), CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        self.conn.execute(
            "UPDATE bot_jobs SET turn_id = ?2 WHERE id = ?1",
            params![id, turn_id],
        )?;
        Ok(())
    }

    /// Links a background job to the schedule driving its slices.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn set_schedule(&self, id: &str, schedule_id: &str) -> Result<(), CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        self.conn.execute(
            "UPDATE bot_jobs SET schedule_id = ?2 WHERE id = ?1",
            params![id, schedule_id],
        )?;
        Ok(())
    }

    /// Sets a live run's state (`paused`, `running`), with its reason as
    /// its outcome while it waits.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn set_state(&self, id: &str, state: &str, now_ms: i64) -> Result<bool, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        Ok(self.conn.execute(
            "UPDATE bot_jobs SET state = ?2, updated_ms = ?3
             WHERE id = ?1 AND state IN ('queued', 'running', 'paused')",
            params![id, state, now_ms],
        )? > 0)
    }

    /// Ends a run: its state, outcome and shown result; the text only a
    /// resume needs (the scratchpad, each step's summary) emptied in the
    /// same transaction.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn end(
        &self,
        id: &str,
        state: &str,
        outcome: &str,
        result: Option<&str>,
        now_ms: i64,
    ) -> Result<(), CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        let tx = crate::storage::write_transaction(self.conn)?;
        tx.execute(
            "UPDATE bot_jobs SET state = ?2, outcome = ?3, result = ?4, scratchpad = '[]',
                ended_ms = ?5, updated_ms = ?5
             WHERE id = ?1",
            params![id, state, outcome, result, now_ms],
        )?;
        tx.execute(
            "UPDATE bot_job_steps SET summary = NULL WHERE job_id = ?1 AND summary IS NOT NULL",
            [id],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Appends a step; refused past [`STEPS_MAX`].
    ///
    /// # Errors
    ///
    /// The job is full, a step already holds its place, a field is over
    /// its size; storage.
    pub fn append_step(&self, step: &BotStepRow) -> Result<(), CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        if step.seq < 1 || step.seq > i64::from(STEPS_MAX) {
            return Err(CoreError::Validation {
                subject: "bot step",
                message: format!("step {} is past the job's {STEPS_MAX}", step.seq),
            });
        }
        self.conn.execute(
            &format!(
                "INSERT INTO bot_job_steps ({STEP_COLUMNS})
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)"
            ),
            params![
                step.job_id,
                step.seq,
                step.kind,
                step.at_ms,
                step.ms,
                step.tool,
                step.args,
                step.outcome,
                step.refs,
                step.count,
                step.summary,
                step.tokens_in,
                step.tokens_out,
                i64::from(step.untrusted)
            ],
        )?;
        Ok(())
    }

    /// A run's steps after `after_seq`, in order, at most `limit`
    /// ([`STEPS_PAGE`] at most).
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn steps(
        &self,
        job_id: &str,
        after_seq: i64,
        limit: u32,
    ) -> Result<Vec<BotStepRow>, CoreError> {
        let mut statement = self.conn.prepare(&format!(
            "SELECT {STEP_COLUMNS} FROM bot_job_steps WHERE job_id = ?1 AND seq > ?2
             ORDER BY seq LIMIT ?3"
        ))?;
        let rows = statement
            .query_map(params![job_id, after_seq, limit.min(STEPS_PAGE)], step_of)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The runs still queued, running or paused, of `kind`.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn live(&self, kind: &str) -> Result<Vec<BotJobRow>, CoreError> {
        let mut statement = self.conn.prepare(&format!(
            "SELECT {JOB_COLUMNS} FROM bot_jobs
             WHERE state IN ('queued', 'running', 'paused') AND kind = ?1
             ORDER BY created_ms"
        ))?;
        let rows = statement
            .query_map([kind], job_of)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The runs of a turn, newest first.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn of_turn(&self, turn_id: &str) -> Result<Vec<BotJobRow>, CoreError> {
        let mut statement = self.conn.prepare(&format!(
            "SELECT {JOB_COLUMNS} FROM bot_jobs WHERE turn_id = ?1 ORDER BY created_ms DESC"
        ))?;
        let rows = statement
            .query_map([turn_id], job_of)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// At start (ADR-0040 §6.2): turn and sub runs never outlive the app;
    /// any still live is marked `interrupted:app_closed`. How many.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn interrupt_foreground(&self, now_ms: i64) -> Result<usize, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        let tx = crate::storage::write_transaction(self.conn)?;
        tx.execute(
            "UPDATE bot_job_steps SET summary = NULL
             WHERE summary IS NOT NULL AND job_id IN (SELECT id FROM bot_jobs
               WHERE kind IN ('turn', 'sub') AND state IN ('queued', 'running', 'paused'))",
            [],
        )?;
        let n = tx.execute(
            "UPDATE bot_jobs SET state = 'interrupted', outcome = 'interrupted:app_closed',
                scratchpad = '[]', ended_ms = ?1, updated_ms = ?1
             WHERE kind IN ('turn', 'sub') AND state IN ('queued', 'running', 'paused')",
            [now_ms],
        )?;
        tx.commit()?;
        Ok(n)
    }

    /// The scheduler's upkeep: the oldest ended background jobs beyond
    /// `keep` go (their steps with them). How many.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn prune_background(&self, keep: usize) -> Result<usize, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        let keep = i64::try_from(keep).unwrap_or(i64::MAX);
        Ok(self.conn.execute(
            "DELETE FROM bot_jobs WHERE id IN (
                SELECT id FROM bot_jobs WHERE kind = 'background' AND ended_ms IS NOT NULL
                ORDER BY ended_ms DESC LIMIT -1 OFFSET ?1)",
            [keep],
        )?)
    }

    /// Last messages off (ADR-0037 §1.6): the runs that read agents'
    /// words go. How many.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn delete_with_agent_words(&self) -> Result<usize, CoreError> {
        let _hold = SecureHold::on(self.conn)?;
        Ok(self
            .conn
            .execute("DELETE FROM bot_jobs WHERE has_agent_words = 1", [])?)
    }

    /// A Forget (ADR-0037 §1.5): every run whose ref table or refs name
    /// one of `ids` keeps no text of it: its arguments, summaries,
    /// scratchpad and result are emptied. How many runs.
    ///
    /// # Errors
    ///
    /// Storage.
    pub fn forget(&self, ids: &[&str]) -> Result<usize, CoreError> {
        super::secure::forget_held(self.conn, ids, forget_in)
    }
}

/// Whether V59's tables are in `conn` (a memory-only connection, an older
/// snapshot, has none).
///
/// # Errors
///
/// Storage.
pub(crate) fn installed(conn: &Connection) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'bot_jobs'",
        [],
        |row| row.get::<_, i64>(0),
    )
    .map(|n| n > 0)
}

/// Empties Bot's runs (a backup's own copy and the cloud copy keep none,
/// as conversations).
///
/// # Errors
///
/// Storage.
pub(crate) fn empty_in(conn: &Connection) -> rusqlite::Result<()> {
    if installed(conn)? {
        conn.execute_batch("DELETE FROM bot_job_steps; DELETE FROM bot_jobs;")?;
    }
    Ok(())
}

/// [`BotJobsRepo::forget`] inside the caller's transaction (the memory
/// store's erase runs it with the subject's own rows).
///
/// # Errors
///
/// Storage.
pub(crate) fn forget_in(tx: &Connection, ids: &[&str]) -> rusqlite::Result<usize> {
    if !installed(tx)? {
        return Ok(0);
    }
    let mut n = 0;
    for id in ids.iter().filter(|id| !id.is_empty()) {
        let needle = format!("%{}%", serde_json::to_string(id).unwrap_or_default());
        tx.execute(
            "UPDATE bot_job_steps SET args = NULL, summary = NULL
                 WHERE job_id IN (SELECT id FROM bot_jobs WHERE issued LIKE ?1 OR refs LIKE ?1)",
            [&needle],
        )?;
        n += tx.execute(
            "UPDATE bot_jobs SET scratchpad = '[]', result = NULL
                 WHERE issued LIKE ?1 OR refs LIKE ?1",
            [&needle],
        )?;
    }
    Ok(n)
}

/// A Forget's redacted turns (ADR-0037 §1.5, the Bot review's H1): the
/// runs kept with a turn that `subject_id` came from or was used in, and
/// their sub-runs, keep none of its words: the goal (the question as
/// asked), the arguments, summaries, scratchpad and result are emptied.
/// Run inside the erase's transaction, before its turn links go.
///
/// # Errors
///
/// Storage.
pub(crate) fn forget_turns_in(conn: &Connection, subject_id: &str) -> rusqlite::Result<usize> {
    if !installed(conn)? {
        return Ok(0);
    }
    let runs = "SELECT id FROM bot_jobs
                WHERE turn_id IN (SELECT turn_id FROM chat_turn_memory WHERE subject_id = ?1)
                   OR parent_id IN (SELECT id FROM bot_jobs WHERE turn_id IN
                       (SELECT turn_id FROM chat_turn_memory WHERE subject_id = ?1))";
    conn.execute(
        &format!("UPDATE bot_job_steps SET args = NULL, summary = NULL WHERE job_id IN ({runs})"),
        [subject_id],
    )?;
    conn.execute(
        &format!(
            "UPDATE bot_jobs SET goal = '', scratchpad = '[]', result = NULL WHERE id IN ({runs})"
        ),
        [subject_id],
    )
}

#[cfg(test)]
mod tests;
