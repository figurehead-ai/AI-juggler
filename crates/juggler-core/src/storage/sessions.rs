//! Session repository.

use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::de::Error as _;

use crate::error::CoreError;
use crate::model::{
    ConversationId, InstanceKind, InstanceRecord, MachineId, ProfileId, ProjectId, SessionId,
    SessionStatus, Timestamp, TranscriptRef, WindowIdentity,
};

/// AJ-E1502: `session id → (label, pinned at ms)` for sessions with either.
pub type SessionMarks = std::collections::BTreeMap<String, (Option<String>, Option<i64>)>;

/// Converts a stored-JSON parse failure into a row-mapping failure.
fn json_err(e: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
}

/// What a count or a page's order needs of a session, without its row:
/// [`SessionsRepo::briefs`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionBrief {
    /// The session.
    pub id: SessionId,
    /// Its project, when it has one.
    pub project: Option<ProjectId>,
    /// When it was last active (else started), epoch ms.
    pub last_ms: i64,
}

/// One session's conversation: [`SessionsRepo::conversation_links`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversationLink {
    /// The account (tool folder) its launch settings run on.
    pub account: String,
    /// The tool's id for the conversation.
    pub conversation: String,
    /// The session.
    pub session: String,
    /// It has ended (finished, stopped, failed, handed over, or exited at a
    /// limit): no process of it runs the conversation now.
    pub ended: bool,
}

/// Typed read/write access to the `sessions` table.
#[derive(Debug)]
pub struct SessionsRepo<'a> {
    conn: &'a Connection,
    /// AJ-E3013: the attested desktop sessions, when this repo was opened
    /// through [`super::Storage::sessions`].
    attested: Option<&'a super::attested::AttestedSessions>,
}

/// The lifecycle events that set a session's reviewed and archived state
/// ([`SessionsRepo::lifecycle_latest`]); any other event is history only.
pub const STATE_EVENTS: [&str; 4] = ["reviewed", "unreviewed", "archived", "unarchived"];

/// AJ-E2902: each Instance's last status change, `session id → (from,
/// to, at_ms)`.
pub type LastTransitions = std::collections::HashMap<String, (Option<String>, String, i64)>;

impl<'a> SessionsRepo<'a> {
    /// AJ-E3013: the same repo, also reading the attested desktop
    /// sessions' facts ([`Self::pool_facts_of`]).
    #[must_use]
    pub fn with_attested(self, attested: &'a super::attested::AttestedSessions) -> Self {
        Self {
            attested: Some(attested),
            ..self
        }
    }
}

impl SessionsRepo<'_> {
    /// Wraps an open connection.
    #[must_use]
    pub fn new(conn: &Connection) -> SessionsRepo<'_> {
        SessionsRepo {
            conn,
            attested: None,
        }
    }

    /// Inserts a new session record.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on I/O or constraint violations
    /// (unknown profile, duplicate id).
    pub fn insert(&self, session: &InstanceRecord) -> Result<(), CoreError> {
        // AJ-E3013: an attested session's minted id (today's or an earlier
        // edition's) is never a session AI Juggler records (ADR-0020's
        // D-116 addendum).
        if super::attested::is_minted(session.id.as_str()) {
            return Err(CoreError::Validation {
                subject: "session id",
                message: "an attested session's id isn't a session record's".to_owned(),
            });
        }
        self.conn.execute(
            "INSERT INTO instances
                 (id, conversation_id, launch_recipe_id, machine, kind, project, cwd, status,
                  started_at, last_activity, usage_json, transcript_ref_json, attention_json,
                  running_model_json, window_identity_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                session.id.as_str(),
                session.conversation.as_ref().map(ConversationId::as_str),
                session.profile.as_str(),
                session.machine.as_str(),
                session.kind.as_str(),
                session
                    .project
                    .as_ref()
                    .map(crate::model::ProjectId::as_str),
                session.cwd.to_string_lossy(),
                session.status.as_str(),
                session.started_at.millis(),
                session.last_activity.map(Timestamp::millis),
                serde_json::to_string(&session.usage)?,
                session
                    .transcript_ref
                    .as_ref()
                    .map(serde_json::to_string)
                    .transpose()?,
                serde_json::to_string(&session.attention).ok(),
                serde_json::to_string(&session.running).ok(),
                serde_json::to_string(&session.window).ok(),
            ],
        )?;
        self.journal(session.id.as_str(), None, session.status.as_str())?;
        Ok(())
    }

    /// AJ-E1502: sets (or clears, with `None`) the label shown over a
    /// session's own title.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] for an unknown session, or
    /// [`CoreError::Storage`] on SQLite failures.
    pub fn set_label(&self, id: &SessionId, label: Option<&str>) -> Result<(), CoreError> {
        let changed = self.conn.execute(
            "UPDATE instances SET label = ?2 WHERE id = ?1",
            params![id.as_str(), label],
        )?;
        super::accounts::require_changed(changed, "session", id.as_str())
    }

    /// F-rc3g-3: `to` goes on with `from`'s line of work (a hand-over, a
    /// switch, a resume, a start that fell back to its terminal): the name
    /// the person gave `from` and its pin are `to`'s too, each unless `to`
    /// has its own. Nothing when `from` has neither, or either isn't a
    /// session.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn carry_marks(&self, from: &SessionId, to: &SessionId) -> Result<(), CoreError> {
        self.conn.execute(
            "UPDATE instances SET
                 label = COALESCE(label, (SELECT label FROM instances WHERE id = ?1)),
                 pinned_at = COALESCE(pinned_at, (SELECT pinned_at FROM instances WHERE id = ?1))
             WHERE id = ?2",
            params![from.as_str(), to.as_str()],
        )?;
        Ok(())
    }

    /// F-rc3g-3: `to` goes on with the work of a session on another Mac,
    /// which sent the name the person gave it (`label`) and whether it
    /// was pinned: `to` takes them, each unless it has its own.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn give_marks(
        &self,
        to: &SessionId,
        label: Option<&str>,
        pinned: bool,
    ) -> Result<(), CoreError> {
        self.conn.execute(
            "UPDATE instances SET label = COALESCE(label, ?2), pinned_at = COALESCE(pinned_at, ?3)
             WHERE id = ?1",
            params![
                to.as_str(),
                label.filter(|label| !label.trim().is_empty()),
                pinned.then(|| Timestamp::now().millis())
            ],
        )?;
        Ok(())
    }

    /// AJ-E1502: pins a session to the top of its group (now), or unpins it.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] for an unknown session, or
    /// [`CoreError::Storage`] on SQLite failures.
    pub fn set_pinned(&self, id: &SessionId, pinned: bool) -> Result<(), CoreError> {
        let changed = self.conn.execute(
            "UPDATE instances SET pinned_at = ?2 WHERE id = ?1",
            params![id.as_str(), pinned.then(|| Timestamp::now().millis())],
        )?;
        super::accounts::require_changed(changed, "session", id.as_str())
    }

    /// AJ-E1502: every session with a label or a pin, `session id →
    /// (label, pinned at)`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn marks(&self) -> Result<SessionMarks, CoreError> {
        let mut statement = self.conn.prepare(
            "SELECT id, label, pinned_at FROM instances
             WHERE label IS NOT NULL OR pinned_at IS NOT NULL",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                ),
            ))
        })?;
        let mut out = std::collections::BTreeMap::new();
        for row in rows {
            let (id, marks) = row?;
            out.insert(id, marks);
        }
        Ok(out)
    }

    /// AJ-E1004: appends one status transition to the journal (the single
    /// source the overnight summary reads; never rewritten).
    fn journal(&self, id: &str, from: Option<&str>, to: &str) -> Result<(), CoreError> {
        self.conn.execute(
            "INSERT INTO instance_transitions (session_id, from_status, to_status, at_ms)
             VALUES (?1, ?2, ?3, ?4)",
            params![id, from, to, Timestamp::now().millis()],
        )?;
        Ok(())
    }

    /// AJ-E1005/AJ-E1007: appends one lifecycle event (`reviewed`,
    /// `archived`, `unarchived`) for `id`, timestamped now.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] for an unknown Instance, or
    /// [`CoreError::Storage`] on SQLite failures.
    pub fn record_lifecycle(&self, id: &SessionId, event: &str) -> Result<i64, CoreError> {
        self.get(id)?; // NotFound for an unknown Instance
        let at = Timestamp::now().millis();
        self.conn.execute(
            "INSERT INTO instance_lifecycle (session_id, event, at_ms) VALUES (?1, ?2, ?3)",
            params![id.as_str(), event, at],
        )?;
        Ok(at)
    }

    /// AJ-E3704 G7: appends `id`'s ending (`event`, an
    /// [`crate::model::ending_event`]) with its facts (`facts`: a JSON
    /// object, `instance_lifecycle.facts`; `None` keeps the column `NULL`),
    /// timestamped now. Returns the row's id (for [`Self::set_end_fact`])
    /// and its time. The app records every ending through one helper
    /// (`features/sessions/ended.rs`), which calls this.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] for an unknown Instance, or
    /// [`CoreError::Storage`] on SQLite failures.
    pub fn record_ending(
        &self,
        id: &SessionId,
        event: &str,
        facts: Option<&str>,
    ) -> Result<(i64, i64), CoreError> {
        self.get(id)?;
        let at = Timestamp::now().millis();
        self.conn.execute(
            "INSERT INTO instance_lifecycle (session_id, event, at_ms, facts) VALUES (?1, ?2, ?3, ?4)",
            params![id.as_str(), event, at, facts],
        )?;
        Ok((self.conn.last_insert_rowid(), at))
    }

    /// AJ-E3704 G7: sets one end fact (`key`, a plain name such as
    /// `edited_files`) on the ending at `rowid`, once: an ending that holds
    /// it already keeps its value, as `to_epoch` is set once. `true` when
    /// it was set.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn set_end_fact(&self, rowid: i64, key: &str, value: i64) -> Result<bool, CoreError> {
        let path = format!("$.{key}");
        let changed = self.conn.execute(
            "UPDATE instance_lifecycle SET facts = json_set(COALESCE(facts, '{}'), ?2, ?3) \
             WHERE rowid = ?1 AND event LIKE 'ended: %' AND json_extract(COALESCE(facts, '{}'), ?2) IS NULL",
            params![rowid, path, value],
        )?;
        Ok(changed > 0)
    }

    /// AJ-E3704 G7: `id`'s newest ending, `(rowid, at_ms)`; `None` when
    /// it has none.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn last_ending(&self, id: &SessionId) -> Result<Option<(i64, i64)>, CoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT rowid, at_ms FROM instance_lifecycle \
                 WHERE session_id = ?1 AND event LIKE 'ended: %' ORDER BY rowid DESC LIMIT 1",
                params![id.as_str()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?)
    }

    /// AJ-E3704 G7: the facts kept on the ending at `rowid` (`None` when
    /// none were kept or there is no such row).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn end_facts(&self, rowid: i64) -> Result<Option<String>, CoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT facts FROM instance_lifecycle WHERE rowid = ?1",
                params![rowid],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten())
    }

    /// AJ-E2910: [`Self::record_lifecycle`] for many Instances in one
    /// transaction (all or none), at one instant.
    ///
    /// # Errors
    ///
    /// [`CoreError::NotFound`] for an unknown Instance (nothing is
    /// recorded), or [`CoreError::Storage`] on SQLite failures.
    pub fn record_lifecycle_many(&self, ids: &[SessionId], event: &str) -> Result<i64, CoreError> {
        let at = Timestamp::now().millis();
        let tx = crate::storage::write_transaction(self.conn)?;
        for id in ids {
            self.get(id)?;
            tx.execute(
                "INSERT INTO instance_lifecycle (session_id, event, at_ms) VALUES (?1, ?2, ?3)",
                params![id.as_str(), event, at],
            )?;
        }
        tx.commit()?;
        Ok(at)
    }

    /// AJ-E1005/AJ-E1007: the latest state event (`STATE_EVENTS`: reviewed
    /// or archived, and their undoing) per Instance, `session id → (event,
    /// at_ms)`; Instances without one are absent. Other lifecycle events (a
    /// restart, AJ-E1509) are history only and never change that state.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn lifecycle_latest(
        &self,
    ) -> Result<std::collections::BTreeMap<String, (String, i64)>, CoreError> {
        let mut statement = self
            .conn
            .prepare(&format!(
                "SELECT session_id, event, at_ms FROM instance_lifecycle WHERE event IN ({}) ORDER BY rowid",
                STATE_EVENTS.map(|event| format!("'{event}'")).join(", ")
            ))?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        let mut latest = std::collections::BTreeMap::new();
        for row in rows {
            let (id, event, at) = row?;
            latest.insert(id, (event, at));
        }
        Ok(latest)
    }

    /// AJ-E1007: every lifecycle event of `id`, oldest first:
    /// `(event, at_ms)`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn lifecycle_events(&self, id: &SessionId) -> Result<Vec<(String, i64)>, CoreError> {
        let mut statement = self.conn.prepare(
            "SELECT event, at_ms FROM instance_lifecycle WHERE session_id = ?1 ORDER BY rowid",
        )?;
        let rows =
            statement.query_map(params![id.as_str()], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// D-96 C: each session's last ending ([`crate::model::ending_event`]), `session id
    /// → (ending, detail)`; sessions without one are absent.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn endings(
        &self,
    ) -> Result<std::collections::BTreeMap<String, (crate::model::Ending, Option<String>)>, CoreError>
    {
        let mut statement = self.conn.prepare(
            "SELECT session_id, event FROM instance_lifecycle WHERE event LIKE 'ended: %' ORDER BY rowid",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut out = std::collections::BTreeMap::new();
        for row in rows {
            let (id, event) = row?;
            if let Some(ending) = crate::model::ending_of(&event) {
                out.insert(id, ending);
            }
        }
        Ok(out)
    }

    /// AJ-E1004: every status transition of `id`, oldest first:
    /// `(from, to, at_ms)` — `from` is `None` for the first one.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn transitions(
        &self,
        id: &SessionId,
    ) -> Result<Vec<(Option<String>, String, i64)>, CoreError> {
        let mut statement = self.conn.prepare(
            "SELECT from_status, to_status, at_ms FROM instance_transitions
             WHERE session_id = ?1 ORDER BY rowid",
        )?;
        let rows = statement.query_map(params![id.as_str()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// AJ-E2902: each Instance's last status change, `session id →
    /// (from, to, at_ms)`, in one read (what a session was doing when it
    /// ended: stopped while stuck reads as probably stuck; and when).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn last_transitions(&self) -> Result<LastTransitions, CoreError> {
        let mut statement = self.conn.prepare(
            "SELECT session_id, from_status, to_status, at_ms FROM instance_transitions
             WHERE rowid IN (SELECT MAX(rowid) FROM instance_transitions GROUP BY session_id)",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                ),
            ))
        })?;
        rows.collect::<Result<_, _>>().map_err(CoreError::Storage)
    }

    /// AJ-E2903: how many times each Instance went stuck since `since_ms`
    /// (its recorded status changes into `stuck`), in one read.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn stuck_episodes_since(
        &self,
        since_ms: i64,
    ) -> Result<std::collections::HashMap<String, u32>, CoreError> {
        let mut statement = self.conn.prepare(
            "SELECT session_id, COUNT(*) FROM instance_transitions
             WHERE to_status = 'stuck' AND at_ms >= ?1 GROUP BY session_id",
        )?;
        let rows = statement.query_map(params![since_ms], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?))
        })?;
        rows.collect::<Result<_, _>>().map_err(CoreError::Storage)
    }

    /// AJ-E1004: the Instances that changed status since `since_ms`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn changed_since(&self, since_ms: i64) -> Result<Vec<SessionId>, CoreError> {
        let mut statement = self
            .conn
            .prepare("SELECT DISTINCT session_id FROM instance_transitions WHERE at_ms >= ?1")?;
        let rows = statement.query_map(params![since_ms], |row| row.get::<_, String>(0))?;
        rows.map(|row| row.map(SessionId::new))
            .collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Storage)
    }

    /// Updates an existing session record by id.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] when the id does not exist,
    /// [`CoreError::Storage`] on SQLite failures, or
    /// [`CoreError::Serialization`] for values that cannot be stored.
    pub fn update(&self, session: &InstanceRecord) -> Result<(), CoreError> {
        let before: Option<String> = self
            .conn
            .query_row(
                "SELECT status FROM instances WHERE id = ?1",
                params![session.id.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        let changed = self.conn.execute(
            "UPDATE instances SET
                 conversation_id = ?2, status = ?3, last_activity = ?4,
                 usage_json = ?5, transcript_ref_json = ?6, project = ?7,
                 attention_json = ?8, running_model_json = ?9,
                 window_identity_json = ?10
             WHERE id = ?1",
            params![
                session.id.as_str(),
                session.conversation.as_ref().map(ConversationId::as_str),
                session.status.as_str(),
                session.last_activity.map(Timestamp::millis),
                serde_json::to_string(&session.usage)?,
                session
                    .transcript_ref
                    .as_ref()
                    .map(serde_json::to_string)
                    .transpose()?,
                session
                    .project
                    .as_ref()
                    .map(crate::model::ProjectId::as_str),
                serde_json::to_string(&session.attention).ok(),
                serde_json::to_string(&session.running).ok(),
                serde_json::to_string(&session.window).ok(),
            ],
        )?;
        super::accounts::require_changed(changed, "session", session.id.as_str())?;
        if let Some(before) = before
            && before != session.status.as_str()
        {
            self.journal(session.id.as_str(), Some(&before), session.status.as_str())?;
        }
        Ok(())
    }

    /// Fetches one session by id.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] when missing, [`CoreError::Storage`]
    /// on SQLite failures, or [`CoreError::Serialization`] when stored state
    /// cannot be interpreted (degrades as an error, never a panic).
    pub fn get(&self, id: &SessionId) -> Result<InstanceRecord, CoreError> {
        self.conn
            .query_row(
                "SELECT * FROM instances WHERE id = ?1",
                params![id.as_str()],
                map_session,
            )
            .optional()?
            .ok_or_else(|| super::accounts::not_found("session", id.as_str()))
    }

    /// The working folders of this machine's sessions that haven't ended
    /// (one cheap query: the machine sampler's disks-in-use read, AJ-E1401 —
    /// never the whole history, never another Mac's paths).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn active_cwds(&self, machine: &MachineId) -> Result<Vec<std::path::PathBuf>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT DISTINCT cwd FROM instances
             WHERE machine = ?1 AND status NOT IN {ENDED}"
        ))?;
        let rows = stmt.query_map(params![machine.as_str()], |row| row.get::<_, String>(0))?;
        rows.map(|row| {
            row.map(std::path::PathBuf::from)
                .map_err(CoreError::Storage)
        })
        .collect()
    }

    /// The sessions that haven't ended, newest first: one query for a
    /// frequent tick, never the whole history (AJ-E1520).
    ///
    /// # Errors
    ///
    /// Same as [`SessionsRepo::get`].
    pub fn live(&self) -> Result<Vec<InstanceRecord>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT * FROM instances WHERE status NOT IN {ENDED} ORDER BY started_at DESC, id"
        ))?;
        let rows = stmt.query_map([], map_session)?;
        rows.map(|row| row.map_err(CoreError::Storage)).collect()
    }

    /// The working set, newest first: every session that hasn't ended, is
    /// pinned or was active since `all_since_ms` (the last day: the rail's
    /// "ended today" counts stay true), and the `recent` newest that ended
    /// since `since_ms`. What
    /// the rail and the app's lists hold (0.1.5 review: they read the
    /// whole history); History and the Sessions tabs page the rest.
    ///
    /// # Errors
    ///
    /// Same as [`SessionsRepo::get`].
    pub fn working_set(
        &self,
        all_since_ms: i64,
        since_ms: i64,
        recent: usize,
    ) -> Result<Vec<InstanceRecord>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT * FROM instances
              WHERE status NOT IN {ENDED} OR pinned_at IS NOT NULL
                 OR COALESCE(last_activity, started_at) >= ?3
                 OR id IN (SELECT id FROM instances
                            WHERE status IN {ENDED}
                              AND COALESCE(last_activity, started_at) >= ?1
                            ORDER BY COALESCE(last_activity, started_at) DESC, id
                            LIMIT ?2)
              ORDER BY started_at DESC, id"
        ))?;
        let rows = stmt.query_map(
            params![
                since_ms,
                i64::try_from(recent).unwrap_or(i64::MAX),
                all_since_ms
            ],
            map_session,
        )?;
        rows.map(|row| row.map_err(CoreError::Storage)).collect()
    }

    /// Every session's id, project and last activity: one narrow pass for
    /// what counts sessions or orders a page of them (a pool's members,
    /// AJ-E1702), never their whole rows; a page reads its own rows by id
    /// ([`SessionsRepo::get_many`]).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn briefs(&self) -> Result<Vec<SessionBrief>, CoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, project, COALESCE(last_activity, started_at) FROM instances")?;
        let rows = stmt.query_map([], |row| {
            Ok(SessionBrief {
                id: SessionId::new(row.get::<_, String>(0)?),
                project: row.get::<_, Option<String>>(1)?.map(ProjectId::new),
                last_ms: row.get(2)?,
            })
        })?;
        rows.map(|row| row.map_err(CoreError::Storage)).collect()
    }

    /// What the pools' resolver needs of every session (AJ-E3004): its
    /// project, App, Account, Tool and Mac, in one narrow pass. Its App
    /// is the one it was recorded in, else (one in a desktop app) the one
    /// desktop App on its folder (rc22, A3: `places::app_of`'s rule),
    /// else its folder's CLI App. The
    /// Account is the one its folder's sign-in was last read as; `None`
    /// when that isn't known ("Account unknown").
    ///
    /// AJ-E3013: and every attested desktop session while its facts are
    /// fresh (kept in memory: no query, no attestation), so the pools'
    /// tallies count a connected desktop member as any other session.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn pool_facts(&self) -> Result<Vec<crate::pools::SessionFacts>, CoreError> {
        let mut all = self.pool_facts_where("", [])?;
        if let Some(attested) = self.attested {
            all.extend(attested.fresh());
        }
        Ok(all)
    }

    /// [`Self::pool_facts`] for one session; `None` when it isn't there.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn pool_facts_of(
        &self,
        session: &SessionId,
    ) -> Result<Option<crate::pools::SessionFacts>, CoreError> {
        // AJ-E3013: an attested session (no row in `instances`) has the
        // facts its attestation kept, while they're fresh.
        if super::attested::is_attested_id(session.as_str()) {
            return Ok(self.attested.and_then(|attested| attested.get(session)));
        }
        Ok(self
            .pool_facts_where("WHERE i.id = ?1", [session.as_str()])?
            .into_iter()
            .next())
    }

    fn pool_facts_where<const N: usize>(
        &self,
        filter: &str,
        args: [&str; N],
    ) -> Result<Vec<crate::pools::SessionFacts>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT i.id, i.project,
                    COALESCE(i.app_id,
                             CASE WHEN i.kind = 'desktop' THEN (
                                 SELECT MIN(d.id) FROM apps d
                                  WHERE d.kind = 'desktop' AND d.hidden = 0
                                    AND d.folder_id = r.account_id
                                 HAVING COUNT(*) = 1) END,
                             'cli:' || r.account_id),
                    a.subscription_id,
                    a.provider_id, i.machine, r.account_id, i.conversation_id
               FROM instances i
               LEFT JOIN launch_recipes r ON r.id = i.launch_recipe_id
               LEFT JOIN accounts a ON a.id = r.account_id {filter}"
        ))?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args), |row| {
            Ok(crate::pools::SessionFacts {
                session: SessionId::new(row.get::<_, String>(0)?),
                work: None,
                project: row.get::<_, Option<String>>(1)?.map(ProjectId::new),
                app: row.get(2)?,
                account: row.get(3)?,
                tool: row.get(4)?,
                mac: row.get(5)?,
                conversation: match (
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                ) {
                    (Some(folder), Some(id)) => Some((folder, id)),
                    _ => None,
                },
            })
        })?;
        rows.map(|row| row.map_err(CoreError::Storage)).collect()
    }

    /// 0.1.8: the user's label of each session that has one and knows
    /// its conversation, `(account, conversation, label)` (the cost table
    /// names a session as the rail does). By account too: a switch to
    /// another account of the same tool keeps the conversation's id there
    /// (see [`Self::conversation_links`]). Only labelled sessions: a few
    /// rows, oldest session first (a map made from them keeps the newest
    /// name a conversation was given, F-rc3g-4).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn conversation_labels(&self) -> Result<Vec<(String, String, String)>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT r.account_id, i.conversation_id, i.label FROM instances i \
             JOIN launch_recipes r ON r.id = i.launch_recipe_id \
             WHERE i.conversation_id IS NOT NULL AND i.label IS NOT NULL \
             ORDER BY i.started_at, i.id",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        rows.map(|row| row.map_err(CoreError::Storage)).collect()
    }

    /// Each session's conversation ([`ConversationLink`]), oldest session
    /// first: one cheap read for the conversations list (never the
    /// sessions' whole rows). The account tells one copy of a conversation
    /// from another: a switch to another account of the same tool
    /// continues the conversation under the same id there.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn conversation_links(&self) -> Result<Vec<ConversationLink>, CoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT r.account_id, i.conversation_id, i.id, \
                    i.status IN {ENDED} OR i.status = 'quota_blocked' FROM instances i \
             JOIN launch_recipes r ON r.id = i.launch_recipe_id \
             WHERE i.conversation_id IS NOT NULL ORDER BY i.started_at, i.id"
        ))?;
        let rows = stmt.query_map([], |row| {
            Ok(ConversationLink {
                account: row.get(0)?,
                conversation: row.get(1)?,
                session: row.get(2)?,
                ended: row.get(3)?,
            })
        })?;
        rows.map(|row| row.map_err(CoreError::Storage)).collect()
    }

    /// These sessions (the ones of them that exist), newest first.
    ///
    /// # Errors
    ///
    /// Same as [`SessionsRepo::get`].
    pub fn get_many(&self, ids: &[SessionId]) -> Result<Vec<InstanceRecord>, CoreError> {
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(record) = self
                .conn
                .query_row(
                    "SELECT * FROM instances WHERE id = ?1",
                    params![id.as_str()],
                    map_session,
                )
                .optional()?
            {
                out.push(record);
            }
        }
        out.sort_by(|a, b| {
            b.started_at
                .cmp(&a.started_at)
                .then_with(|| a.id.as_str().cmp(b.id.as_str()))
        });
        Ok(out)
    }

    /// AJ-E822: every session, newest first, light: what a list chooses its
    /// rows by (ids, App and project, status, times, the running model a
    /// search matches), with usage, transcript, attention and window left
    /// empty. Not for showing a session: read the page's own with
    /// [`Self::get_many`]. History's first page read every column of every
    /// session (94 of its 111 ms over 10 000).
    ///
    /// # Errors
    ///
    /// Same as [`SessionsRepo::get`].
    pub fn list_light(&self) -> Result<Vec<InstanceRecord>, CoreError> {
        self.light(
            &format!("SELECT {LIGHT} FROM instances ORDER BY started_at DESC, id"),
            Vec::new(),
        )
    }

    /// AJ-E822: the open sessions (not ended), light, newest first: the few
    /// a list ranks by their live state.
    ///
    /// # Errors
    ///
    /// Same as [`SessionsRepo::get`].
    pub fn open_light(&self) -> Result<Vec<InstanceRecord>, CoreError> {
        let sql = format!(
            "SELECT {LIGHT} FROM instances WHERE status NOT IN {ENDED} \
             ORDER BY started_at DESC, id"
        );
        self.light(&sql, Vec::new())
    }

    /// The light rows `sql` selects with `values` bound.
    fn light(
        &self,
        sql: &str,
        values: Vec<rusqlite::types::Value>,
    ) -> Result<Vec<InstanceRecord>, CoreError> {
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(values), |row| {
            map_row(row, Columns::Light)
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// AJ-E822: up to `limit` ended sessions, light, in a list's order for
    /// them: newest last activity first (its start when it has none), then
    /// id; after `after` (that last activity in ms, and the id) when given;
    /// only `project`'s when given. Read through `idx_instances_recent`
    /// (V65), so a page reads about a page.
    ///
    /// # Errors
    ///
    /// Same as [`SessionsRepo::get`].
    pub fn ended_light_after(
        &self,
        after: Option<(i64, &str)>,
        project: Option<&str>,
        limit: u32,
    ) -> Result<Vec<InstanceRecord>, CoreError> {
        // Only the conditions given, so SQLite seeks the index to the cursor
        // instead of scanning from its start.
        let mut sql = format!("SELECT {LIGHT} FROM instances WHERE status IN {ENDED}");
        let mut values: Vec<rusqlite::types::Value> = Vec::new();
        if let Some((ms, id)) = after {
            sql.push_str(
                " AND COALESCE(last_activity, started_at) <= ? \
                 AND (COALESCE(last_activity, started_at) < ? OR id > ?)",
            );
            values.extend([ms.into(), ms.into(), id.to_owned().into()]);
        }
        if let Some(project) = project {
            sql.push_str(" AND project = ?");
            values.push(project.to_owned().into());
        }
        sql.push_str(" ORDER BY COALESCE(last_activity, started_at) DESC, id LIMIT ?");
        values.push(i64::from(limit).into());
        self.light(&sql, values)
    }

    /// Lists sessions, newest first, optionally filtered by profile.
    ///
    /// # Errors
    ///
    /// Same as [`SessionsRepo::get`].
    pub fn list(&self, profile: Option<&ProfileId>) -> Result<Vec<InstanceRecord>, CoreError> {
        let mut out = Vec::new();
        if let Some(profile) = profile {
            let mut stmt = self.conn.prepare(
                "SELECT * FROM instances WHERE launch_recipe_id = ?1 ORDER BY started_at DESC, id",
            )?;
            let rows = stmt.query_map(params![profile.as_str()], map_session)?;
            for row in rows {
                out.push(row?);
            }
        } else {
            let mut stmt = self
                .conn
                .prepare("SELECT * FROM instances ORDER BY started_at DESC, id")?;
            let rows = stmt.query_map([], map_session)?;
            for row in rows {
                out.push(row?);
            }
        }
        Ok(out)
    }
}

/// The statuses of a session that has ended, as SQL (`SessionStatus`'s
/// `Finished`, `Stopped`, `Failed`, `HandedOver`).
const ENDED: &str = "('finished', 'stopped', 'failed', 'handed_over')";

/// The columns a light read takes ([`Columns::Light`]).
const LIGHT: &str = "id, conversation_id, launch_recipe_id, machine, kind, project, cwd, \
                     status, started_at, last_activity, running_model_json, attention_json";

/// AJ-E822 (V65): ended sessions in a list's order, so a page of them is
/// read without sorting every session ([`SessionsRepo::ended_light_after`]).
pub(crate) const RECENT_INDEX: &str = "CREATE INDEX IF NOT EXISTS idx_instances_recent
    ON instances(COALESCE(last_activity, started_at) DESC, id);";

/// Which of a session's columns a query read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Columns {
    /// Every column (`SELECT *`).
    All,
    /// [`SessionsRepo::list_light`]'s: no usage, transcript or window,
    /// which are left empty. Its attention is read: a list ranks a session
    /// that ended at its limit as ended, never as one that needs the user.
    Light,
}

/// Maps a row to an [`InstanceRecord`] (row values unchanged; ADR-0008 A-1).
fn map_session(row: &Row<'_>) -> rusqlite::Result<InstanceRecord> {
    map_row(row, Columns::All)
}

/// Maps a row of `columns` to an [`InstanceRecord`].
fn map_row(row: &Row<'_>, columns: Columns) -> rusqlite::Result<InstanceRecord> {
    let all = columns == Columns::All;
    let status_raw: String = row.get("status")?;
    let kind_raw: String = row.get("kind")?;
    let usage_json: Option<String> = if all { row.get("usage_json")? } else { None };
    let transcript_json: Option<String> = if all {
        row.get("transcript_ref_json")?
    } else {
        None
    };
    let attention_json: Option<String> = row.get("attention_json")?;
    let running_json: Option<String> = row.get("running_model_json")?;
    let window_json: Option<String> = if all {
        row.get("window_identity_json")?
    } else {
        None
    };
    Ok(InstanceRecord {
        id: SessionId::new(row.get::<_, String>("id")?),
        conversation: row
            .get::<_, Option<String>>("conversation_id")?
            .map(ConversationId::new),
        profile: ProfileId::new(row.get::<_, String>("launch_recipe_id")?),
        machine: MachineId::new(row.get::<_, String>("machine")?),
        kind: InstanceKind::parse(&kind_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                0,
                rusqlite::types::Type::Text,
                Box::new(serde_json::Error::custom(format!(
                    "unknown instance kind: {kind_raw}"
                ))),
            )
        })?,
        project: row.get::<_, Option<String>>("project")?.map(ProjectId::new),
        cwd: PathBuf::from(row.get::<_, String>("cwd")?),
        // Unknown status values (e.g. written by a future build that somehow
        // shares this database) degrade to an error, never a panic.
        status: SessionStatus::parse(&status_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                0,
                rusqlite::types::Type::Text,
                Box::new(serde_json::Error::custom(format!(
                    "unknown session status: {status_raw}"
                ))),
            )
        })?,
        started_at: crate::model::Timestamp::from_millis(row.get("started_at")?),
        last_activity: row
            .get::<_, Option<i64>>("last_activity")?
            .map(crate::model::Timestamp::from_millis),
        usage: usage_json
            .as_deref()
            .map(serde_json::from_str)
            .transpose()
            .map_err(json_err)?
            .unwrap_or_default(),
        transcript_ref: transcript_json
            .as_deref()
            .map(serde_json::from_str::<TranscriptRef>)
            .transpose()
            .map_err(json_err)?,
        // A malformed/legacy attention blob degrades to `None` — the
        // reason is advisory display state, never a row-breaking value.
        attention: attention_json
            .as_deref()
            .map(serde_json::from_str::<crate::model::AttentionReason>)
            .transpose()
            .ok()
            .flatten(),
        // Same degrade rule for the observed running model (AJ-E412):
        // never a row-breaking value, never guessed back.
        running: running_json
            .as_deref()
            .map(serde_json::from_str::<crate::model::RunningModel>)
            .transpose()
            .ok()
            .flatten(),
        // Same degrade rule for the window identity (AJ-E414): advisory
        // targeting state, never a row-breaking value.
        window: window_json
            .as_deref()
            .map(serde_json::from_str::<WindowIdentity>)
            .transpose()
            .ok()
            .flatten(),
    })
}
