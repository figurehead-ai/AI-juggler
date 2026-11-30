//! Switch Graph repository (AJ-E201; pass2/02 §2).
//!
//! Work items, instance-epochs, and append-only switch edges.
//! Invariant S-G1 is enforced structurally: the API exposes INSERTs
//! plus exactly three state transitions on an edge (launch fill,
//! confirm, fail) — there is no update or delete for epochs, edges,
//! or works, and no path rewrites `created_at`, lineage, or
//! mechanism. Undo and merge insert compensating rows. Each transition
//! stamps `state_changed_at` in its own `UPDATE` (V58, AJ-E3704 G2):
//! part of the transition, as `to_epoch` is for launch; an edge from
//! before V58 keeps `NULL` (no backfill: no finish time is claimed
//! that nobody measured).
//!
//! Invariant S-G2 is structural too: every edge and epoch hangs off
//! a `work_items` row that references exactly one project, so a
//! cross-project "edge" cannot be expressed (cross-project moves are
//! T4 pack exports, never edges — `cwd` is baked into every native
//! format).

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::error::CoreError;
use crate::model::{
    AccountId, EdgeActor, EdgeState, Epoch, EpochId, FailureStage, HarnessId, MachineId,
    ManifestEntry, PackId, ProjectId, SessionId, SwitchEdge, SwitchEdgeId, SwitchMechanism,
    Timestamp, WorkItem, WorkItemId,
};

/// Typed append-only access to the Switch Graph tables (schema v20).
#[derive(Debug)]
pub struct SwitchGraphRepo<'a> {
    conn: &'a Connection,
}

impl SwitchGraphRepo<'_> {
    /// Wraps an open connection.
    #[must_use]
    pub fn new(conn: &Connection) -> SwitchGraphRepo<'_> {
        SwitchGraphRepo { conn }
    }

    /// Creates a new Work item under one project (Invariant S-G2:
    /// the graph is per-project from birth).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn create_work(&self, project: &ProjectId, title: &str) -> Result<WorkItem, CoreError> {
        let now = Timestamp::now();
        let record = WorkItem {
            id: WorkItemId::new(format!("work-{}", time_suffix(now))),
            project: project.clone(),
            title: title.to_owned(),
            created_at: now,
        };
        self.conn.execute(
            "INSERT INTO work_items (id, project, title, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                record.id.as_str(),
                record.project.as_str(),
                record.title,
                record.created_at.millis()
            ],
        )?;
        Ok(record)
    }

    /// Adopts a work item another machine created (AJ-E706: the same
    /// id on both machines, under THIS machine's project). Idempotent.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn adopt_work(
        &self,
        id: &WorkItemId,
        project: &ProjectId,
        title: &str,
    ) -> Result<(), CoreError> {
        self.conn.execute(
            "INSERT OR IGNORE INTO work_items (id, project, title, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                id.as_str(),
                project.as_str(),
                title,
                Timestamp::now().millis()
            ],
        )?;
        Ok(())
    }

    /// Records a mirror of an epoch that lives on another machine
    /// (AJ-E706); a repeat is ignored (epochs are immutable).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn mirror_epoch(&self, epoch: &Epoch) -> Result<(), CoreError> {
        if self.epoch(&epoch.id)?.is_some() {
            return Ok(());
        }
        self.insert_epoch(epoch)
    }

    /// One epoch by id, when present.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn epoch(&self, id: &EpochId) -> Result<Option<Epoch>, CoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT * FROM epochs WHERE id = ?1",
                params![id.as_str()],
                map_epoch,
            )
            .optional()?)
    }

    /// Fetches a work item by id.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] when missing or
    /// [`CoreError::Storage`] on SQLite failures.
    pub fn work(&self, id: &WorkItemId) -> Result<WorkItem, CoreError> {
        self.conn
            .query_row(
                "SELECT * FROM work_items WHERE id = ?1",
                params![id.as_str()],
                map_work,
            )
            .optional()?
            .ok_or_else(|| super::accounts::not_found("work item", id.as_str()))
    }

    /// Lists a project's work items, newest first.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn works_for_project(&self, project: &ProjectId) -> Result<Vec<WorkItem>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT * FROM work_items WHERE project = ?1
             ORDER BY created_at DESC, id",
        )?;
        let rows = stmt.query_map(params![project.as_str()], map_work)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// AJ-E1702: the Work item each Instance belongs to (the one its
    /// newest epoch is in). Instances that never switched have none.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn works_by_session(
        &self,
    ) -> Result<std::collections::HashMap<SessionId, WorkItemId>, CoreError> {
        Ok(self.epoch_sessions()?.into_iter().collect())
    }

    /// Every epoch's session and Work item, oldest first.
    fn epoch_sessions(&self) -> Result<Vec<(SessionId, WorkItemId)>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT session_ref, work_id FROM epochs
              WHERE session_ref IS NOT NULL ORDER BY rowid",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                SessionId::new(row.get::<_, String>(0)?),
                WorkItemId::new(row.get::<_, String>(1)?),
            ))
        })?;
        rows.map(|row| row.map_err(CoreError::Storage)).collect()
    }

    /// 0.4.1 (the rc27 P1 walk): each Work item's newest session, the one
    /// its line of work goes on in (the session of its newest epoch). A
    /// switch leaves the earlier ones behind: a Work item's Lead is this
    /// one only (D-92).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn work_heads(
        &self,
    ) -> Result<std::collections::HashMap<WorkItemId, SessionId>, CoreError> {
        Ok(self
            .epoch_sessions()?
            .into_iter()
            .map(|(session, work)| (work, session))
            .collect())
    }

    /// The Work item a switch from `session` continues: the one the
    /// session's epochs are already in, else a new one — one line of work
    /// per Work item, so what hangs off it (a pool, AJ-E1702) follows that
    /// work and not every switch in the project.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn work_for_switch(
        &self,
        project: &ProjectId,
        session: &SessionId,
        title: &str,
    ) -> Result<WorkItem, CoreError> {
        let existing: Option<String> = self
            .conn
            .query_row(
                "SELECT e.work_id FROM epochs e JOIN work_items w ON w.id = e.work_id
                  WHERE e.session_ref = ?1 AND w.project = ?2
                  ORDER BY e.rowid DESC LIMIT 1",
                params![session.as_str(), project.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        match existing {
            Some(id) => self.work(&WorkItemId::new(id)),
            None => self.create_work(project, title),
        }
    }

    /// Appends an epoch node (INSERT only — epochs are immutable).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures (including
    /// foreign-key violations for a missing work item).
    pub fn insert_epoch(&self, epoch: &Epoch) -> Result<(), CoreError> {
        self.conn.execute(
            "INSERT INTO epochs (id, work_id, session_ref, native_id, account, provider, resumed_from_epoch, machine_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                epoch.id.as_str(),
                epoch.work.as_str(),
                epoch.session_ref.as_ref().map(SessionId::as_str),
                epoch.native_id,
                epoch.account.as_str(),
                epoch.provider.as_str(),
                epoch.resumed_from_epoch.as_ref().map(EpochId::as_str),
                epoch.machine.as_ref().map(MachineId::as_str),
            ],
        )?;
        Ok(())
    }

    /// Appends a switch edge in a pre-launch state (`Staged` or
    /// `Failed`); `to_epoch` is filled later by
    /// [`Self::mark_launched`] (INSERT only — edges are append-only,
    /// Invariant S-G1).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures (including
    /// foreign-key violations for missing epochs/works/parents), or
    /// [`CoreError::Storage`] with a constraint message when the
    /// edge carries a `to_epoch` or a non-staged state — use the
    /// state transitions for those.
    pub fn append_edge(&self, edge: &SwitchEdge) -> Result<(), CoreError> {
        if edge.to_epoch.is_some() {
            return Err(CoreError::Storage(rusqlite::Error::ToSqlConversionFailure(
                box_error("to_epoch is filled by mark_launched, never at append"),
            )));
        }
        if !matches!(edge.state, EdgeState::Staged | EdgeState::Failed { .. }) {
            return Err(CoreError::Storage(rusqlite::Error::ToSqlConversionFailure(
                box_error("edges append as Staged or Failed; use transitions after"),
            )));
        }
        let (fail_stage, fail_reason) = match &edge.state {
            EdgeState::Failed { stage, reason } => (Some(stage.as_str()), Some(reason.as_str())),
            _ => (None, None),
        };
        self.conn.execute(
            "INSERT INTO switch_edges (
                id, work_id, from_epoch, to_epoch,
                from_account, to_account, from_provider, to_provider,
                mechanism, pack_id, fidelity_shown, manifest_sha256,
                state, fail_stage, fail_reason, actor,
                parent_edge_a, parent_edge_b, created_at, to_machine
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12,
                       ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
            params![
                edge.id.as_str(),
                edge.work.as_str(),
                edge.from_epoch.as_str(),
                edge.to_epoch.as_ref().map(EpochId::as_str),
                edge.from_account.as_str(),
                edge.to_account.as_str(),
                edge.from_provider.as_str(),
                edge.to_provider.as_str(),
                edge.mechanism.as_str(),
                edge.pack_id.as_ref().map(PackId::as_str),
                edge.fidelity_shown,
                edge.manifest_sha256,
                edge.state.as_str(),
                fail_stage,
                fail_reason,
                edge.actor.as_str(),
                edge.parent_edge_a.as_ref().map(SwitchEdgeId::as_str),
                edge.parent_edge_b.as_ref().map(SwitchEdgeId::as_str),
                edge.created_at.millis(),
                edge.to_machine.as_ref().map(MachineId::as_str),
            ],
        )?;
        Ok(())
    }

    /// State transition: launch succeeded — fills `to_epoch` and
    /// moves the edge to `Launched`. The ONLY write that touches
    /// `to_epoch` (Invariant S-G1: a state transition within one
    /// edge, never a rewrite).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] when the edge is missing or
    /// [`CoreError::Storage`] on SQLite failures (including the
    /// FK check when `to_epoch` does not exist).
    pub fn mark_launched(&self, id: &SwitchEdgeId, to_epoch: &EpochId) -> Result<(), CoreError> {
        self.mark_launched_at(id, to_epoch, Timestamp::now())
    }

    /// [`Self::mark_launched`] at `at`: the transition stamps
    /// `state_changed_at` in the same `UPDATE` (AJ-E3704 G2), so a test
    /// can step its clock.
    ///
    /// # Errors
    ///
    /// As [`Self::mark_launched`].
    pub fn mark_launched_at(
        &self,
        id: &SwitchEdgeId,
        to_epoch: &EpochId,
        at: Timestamp,
    ) -> Result<(), CoreError> {
        let changed = self.conn.execute(
            "UPDATE switch_edges SET state = 'launched', to_epoch = ?2, state_changed_at = ?3
             WHERE id = ?1 AND state IN ('staged', 'verified')",
            params![id.as_str(), to_epoch.as_str(), at.millis()],
        )?;
        if changed == 0 {
            // Distinguish missing edge from an illegal transition.
            self.edge(id)?;
            return Err(CoreError::Storage(rusqlite::Error::ToSqlConversionFailure(
                box_error("edge is not in a launchable state"),
            )));
        }
        Ok(())
    }

    /// State transition: the target confirmed alive — `Launched` →
    /// `Confirmed`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] when the edge is missing or
    /// [`CoreError::Storage`] on SQLite failures / illegal
    /// transitions.
    pub fn mark_confirmed(&self, id: &SwitchEdgeId) -> Result<(), CoreError> {
        self.mark_confirmed_at(id, Timestamp::now())
    }

    /// [`Self::mark_confirmed`] at `at` (stamps `state_changed_at`: when
    /// the switch finished, AJ-E3704 G2).
    ///
    /// # Errors
    ///
    /// As [`Self::mark_confirmed`].
    pub fn mark_confirmed_at(&self, id: &SwitchEdgeId, at: Timestamp) -> Result<(), CoreError> {
        let changed = self.conn.execute(
            "UPDATE switch_edges SET state = 'confirmed', state_changed_at = ?2 \
             WHERE id = ?1 AND state = 'launched'",
            params![id.as_str(), at.millis()],
        )?;
        if changed == 0 {
            self.edge(id)?;
            return Err(CoreError::Storage(rusqlite::Error::ToSqlConversionFailure(
                box_error("edge is not launched"),
            )));
        }
        Ok(())
    }

    /// The fidelity the switch reached, recorded as it confirms: what was
    /// shown when it was staged, lowered when the source was compacted or
    /// its start left out (D-76). It never rises.
    ///
    /// # Errors
    ///
    /// [`CoreError::Storage`] on SQLite failures.
    pub fn set_fidelity_reached(&self, id: &SwitchEdgeId, label: &str) -> Result<(), CoreError> {
        self.conn.execute(
            "UPDATE switch_edges SET fidelity_shown = ?2 WHERE id = ?1 \
             AND (fidelity_shown IS NULL OR fidelity_shown < ?2)",
            params![id.as_str(), label],
        )?;
        Ok(())
    }

    /// State transition: the switch failed at `stage` — records the
    /// failure on the SAME edge (a failed edge is history, not
    /// something to rewrite; a retry appends a NEW edge).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] when the edge is missing or
    /// [`CoreError::Storage`] on SQLite failures / illegal
    /// transitions (a terminal edge cannot fail again).
    pub fn mark_failed(
        &self,
        id: &SwitchEdgeId,
        stage: FailureStage,
        reason: &str,
    ) -> Result<(), CoreError> {
        self.mark_failed_at(id, stage, reason, Timestamp::now())
    }

    /// [`Self::mark_failed`] at `at` (stamps `state_changed_at`, AJ-E3704
    /// G2).
    ///
    /// # Errors
    ///
    /// As [`Self::mark_failed`].
    pub fn mark_failed_at(
        &self,
        id: &SwitchEdgeId,
        stage: FailureStage,
        reason: &str,
        at: Timestamp,
    ) -> Result<(), CoreError> {
        let changed = self.conn.execute(
            "UPDATE switch_edges
             SET state = 'failed', fail_stage = ?2, fail_reason = ?3, state_changed_at = ?4
             WHERE id = ?1 AND state IN ('staged', 'verified', 'launched')",
            params![id.as_str(), stage.as_str(), reason, at.millis()],
        )?;
        if changed == 0 {
            self.edge(id)?;
            return Err(CoreError::Storage(rusqlite::Error::ToSqlConversionFailure(
                box_error("edge is not in a failable state"),
            )));
        }
        Ok(())
    }

    /// Fetches an edge by id.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] when missing or
    /// [`CoreError::Storage`] on SQLite failures / corrupt enum
    /// values.
    pub fn edge(&self, id: &SwitchEdgeId) -> Result<SwitchEdge, CoreError> {
        self.conn
            .query_row(
                "SELECT * FROM switch_edges WHERE id = ?1",
                params![id.as_str()],
                map_edge,
            )
            .optional()?
            .ok_or_else(|| super::accounts::not_found("switch edge", id.as_str()))
    }

    /// All epochs of one work item (one query).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn epochs_for_work(&self, work: &WorkItemId) -> Result<Vec<Epoch>, CoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT * FROM epochs WHERE work_id = ?1 ORDER BY rowid")?;
        let rows = stmt.query_map(params![work.as_str()], map_epoch)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// All edges of one work item in insertion order (one query —
    /// no N+1; the graph read is two queries plus this).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn edges_for_work(&self, work: &WorkItemId) -> Result<Vec<SwitchEdge>, CoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT * FROM switch_edges WHERE work_id = ?1 ORDER BY rowid")?;
        let rows = stmt.query_map(params![work.as_str()], map_edge)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// rc21: the conversation the copy `native_id` was made from, as the
    /// latest switch that installed it records it: `(account, its id)`.
    /// `None` when no switch made it (or none recorded the source's id).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn copied_from(&self, native_id: &str) -> Result<Option<(AccountId, String)>, CoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT e.from_account, f.native_id
                   FROM switch_edges e
                   JOIN epochs f ON f.id = e.from_epoch
                   JOIN epochs t ON t.id = e.to_epoch
                  WHERE t.native_id = ?1 AND f.native_id IS NOT NULL
                    AND f.native_id <> ?1 AND e.state <> 'failed'
                  ORDER BY e.rowid DESC LIMIT 1",
                params![native_id],
                |row| Ok((AccountId::new(row.get::<_, String>(0)?), row.get(1)?)),
            )
            .optional()?)
    }

    /// P19: what each same-tool switch carried into the account it went
    /// to: `(account, conversation id, switch time ms)`, the latest switch
    /// per pair. A transplant copies the conversation with its original
    /// times, so in the target's copy every line older than the switch was
    /// spent on an earlier account.
    ///
    /// The id is the copy's own, as installed (the target epoch's): a copy
    /// installed beside one the target already had gets a new id, and the
    /// target's own copy must keep its usage. A failed switch carried
    /// nothing. Between the install and the launch being recorded (a few
    /// seconds, while a usage pass may already read the copy) the target
    /// epoch isn't written yet: for a switch staged in the last
    /// `staged_within_ms` the source's id stands in.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn carried_into(
        &self,
        now_ms: i64,
        staged_within_ms: i64,
    ) -> Result<Vec<(String, String, i64)>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT e.to_account, COALESCE(t.native_id, f.native_id), MAX(e.created_at)
               FROM switch_edges e
               JOIN epochs f ON f.id = e.from_epoch
               LEFT JOIN epochs t ON t.id = e.to_epoch
              WHERE e.mechanism = 'transplant' AND e.state <> 'failed'
                AND (t.native_id IS NOT NULL
                     OR (e.to_epoch IS NULL AND f.native_id IS NOT NULL
                         AND e.created_at >= ?1 - ?2))
              GROUP BY e.to_account, COALESCE(t.native_id, f.native_id)",
        )?;
        let rows = stmt.query_map(params![now_ms, staged_within_ms], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// AJ-E1007: every edge an Instance took part in, oldest first, with
    /// `true` when the work left from it (its epoch is the edge's source)
    /// and `false` when the work arrived at it.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn edges_for_session(
        &self,
        session_ref: &str,
    ) -> Result<Vec<(SwitchEdge, bool)>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT e.*, (e.from_epoch IN (SELECT id FROM epochs WHERE session_ref = ?1)) AS outgoing
               FROM switch_edges e
              WHERE e.from_epoch IN (SELECT id FROM epochs WHERE session_ref = ?1)
                 OR e.to_epoch IN (SELECT id FROM epochs WHERE session_ref = ?1)
              ORDER BY e.rowid",
        )?;
        let rows = stmt.query_map(params![session_ref], |row| {
            let outgoing: bool = row.get("outgoing")?;
            Ok((map_edge(row)?, outgoing))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// SK-11: where a switch carried each session's conversation from,
    /// by the session it made: the latest switch into each. A failed
    /// switch made nothing.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn arrivals(&self) -> Result<std::collections::HashMap<SessionId, Arrival>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT t.session_ref, f.session_ref, e.from_account, e.from_provider, f.native_id
               FROM switch_edges e
               JOIN epochs f ON f.id = e.from_epoch
               JOIN epochs t ON t.id = e.to_epoch
              WHERE t.session_ref IS NOT NULL AND e.state <> 'failed'
              ORDER BY e.rowid",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                SessionId::new(row.get::<_, String>(0)?),
                Arrival {
                    from_session: row.get::<_, Option<String>>(1)?.map(SessionId::new),
                    from_account: AccountId::new(row.get::<_, String>(2)?),
                    from_provider: HarnessId::new(row.get::<_, String>(3)?),
                    from_native_id: row.get(4)?,
                },
            ))
        })?;
        let mut out = std::collections::HashMap::new();
        for row in rows {
            let (to, arrival) = row?;
            // In order: a later switch into the same session wins.
            out.insert(to, arrival);
        }
        Ok(out)
    }

    /// Appends an edge's artifact manifest rows (INSERT only).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures (including
    /// FK violations for a missing edge).
    pub fn append_manifest(
        &self,
        edge: &SwitchEdgeId,
        entries: &[ManifestEntry],
    ) -> Result<(), CoreError> {
        let mut stmt = self.conn.prepare(
            "INSERT INTO artifact_manifests (edge, rel_path, sha256, bytes, kind, disposition)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for entry in entries {
            stmt.execute(params![
                edge.as_str(),
                entry.rel_path,
                entry.sha256,
                i64::try_from(entry.bytes).unwrap_or(i64::MAX),
                entry.kind,
                entry.disposition,
            ])?;
        }
        Ok(())
    }

    /// Reads an edge's manifest rows (insertion order).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Storage`] on SQLite failures.
    pub fn manifest_for(&self, edge: &SwitchEdgeId) -> Result<Vec<ManifestEntry>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT rel_path, sha256, bytes, kind, disposition
             FROM artifact_manifests WHERE edge = ?1 ORDER BY rowid",
        )?;
        let rows = stmt.query_map(params![edge.as_str()], |row| {
            Ok(ManifestEntry {
                rel_path: row.get("rel_path")?,
                sha256: row.get("sha256")?,
                bytes: row.get::<_, i64>("bytes")?.cast_unsigned(),
                kind: row.get("kind")?,
                disposition: row.get("disposition")?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }
}

/// SK-11: what a switch carried into a session: the session it came
/// from and that one's conversation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Arrival {
    /// The session it left, when it was one of AI Juggler's (`None` for
    /// a session another app ran: its account and conversation say it).
    pub from_session: Option<SessionId>,
    /// The account it left.
    pub from_account: AccountId,
    /// That account's tool.
    pub from_provider: HarnessId,
    /// Its conversation's id there, when the tool gave one.
    pub from_native_id: Option<String>,
}

/// The whole graph for one work item — the E209 read shape. Two
/// queries, no N+1.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct WorkGraph {
    /// The work item.
    pub work: WorkItem,
    /// Every epoch node, in insertion order.
    pub epochs: Vec<Epoch>,
    /// Every edge, in insertion order.
    pub edges: Vec<SwitchEdge>,
}

impl SwitchGraphRepo<'_> {
    /// Reads one work item's full graph (two queries).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] for a missing work item or
    /// [`CoreError::Storage`] on SQLite failures.
    pub fn graph(&self, work: &WorkItemId) -> Result<WorkGraph, CoreError> {
        Ok(WorkGraph {
            work: self.work(work)?,
            epochs: self.epochs_for_work(work)?,
            edges: self.edges_for_work(work)?,
        })
    }
}

fn map_work(row: &Row<'_>) -> rusqlite::Result<WorkItem> {
    let id: String = row.get("id")?;
    let project: String = row.get("project")?;
    Ok(WorkItem {
        id: WorkItemId::new(id),
        project: ProjectId::new(project),
        title: row.get("title")?,
        created_at: Timestamp::from_millis(row.get("created_at")?),
    })
}

fn map_epoch(row: &Row<'_>) -> rusqlite::Result<Epoch> {
    let id: String = row.get("id")?;
    let work: String = row.get("work_id")?;
    let account: String = row.get("account")?;
    let provider: String = row.get("provider")?;
    Ok(Epoch {
        id: EpochId::new(id),
        work: WorkItemId::new(work),
        session_ref: row
            .get::<_, Option<String>>("session_ref")?
            .map(SessionId::new),
        native_id: row.get("native_id")?,
        account: AccountId::new(account),
        provider: HarnessId::new(provider),
        resumed_from_epoch: row
            .get::<_, Option<String>>("resumed_from_epoch")?
            .map(EpochId::new),
        machine: row
            .get::<_, Option<String>>("machine_id")?
            .map(MachineId::new),
    })
}

fn map_edge(row: &Row<'_>) -> rusqlite::Result<SwitchEdge> {
    let state_raw: String = row.get("state")?;
    let state = if state_raw == "failed" {
        let stored_stage: String = row
            .get::<_, Option<String>>("fail_stage")?
            .unwrap_or_else(|| "stage".to_owned());
        EdgeState::Failed {
            stage: FailureStage::parse(&stored_stage).unwrap_or(FailureStage::Stage),
            reason: row
                .get::<_, Option<String>>("fail_reason")?
                .unwrap_or_default(),
        }
    } else {
        // Degrade-never-panic: an unknown state string reads as the
        // earliest non-failure state (the write path is typed, so
        // this only guards against hand-edited databases).
        match state_raw.as_str() {
            "verified" => EdgeState::Verified,
            "launched" => EdgeState::Launched,
            "confirmed" => EdgeState::Confirmed,
            _ => EdgeState::Staged,
        }
    };
    let mechanism_raw: String = row.get("mechanism")?;
    let actor_raw: String = row.get("actor")?;
    let id: String = row.get("id")?;
    let work: String = row.get("work_id")?;
    let from_epoch: String = row.get("from_epoch")?;
    let from_account: String = row.get("from_account")?;
    let to_account: String = row.get("to_account")?;
    let from_provider: String = row.get("from_provider")?;
    let to_provider: String = row.get("to_provider")?;
    Ok(SwitchEdge {
        id: SwitchEdgeId::new(id),
        work: WorkItemId::new(work),
        from_epoch: EpochId::new(from_epoch),
        to_epoch: row.get::<_, Option<String>>("to_epoch")?.map(EpochId::new),
        from_account: AccountId::new(from_account),
        to_account: AccountId::new(to_account),
        from_provider: HarnessId::new(from_provider),
        to_provider: HarnessId::new(to_provider),
        mechanism: SwitchMechanism::parse(&mechanism_raw).unwrap_or(SwitchMechanism::Pack),
        pack_id: row.get::<_, Option<String>>("pack_id")?.map(PackId::new),
        fidelity_shown: row.get("fidelity_shown")?,
        manifest_sha256: row.get("manifest_sha256")?,
        state,
        actor: EdgeActor::parse(&actor_raw).unwrap_or(EdgeActor::User),
        parent_edge_a: row
            .get::<_, Option<String>>("parent_edge_a")?
            .map(SwitchEdgeId::new),
        parent_edge_b: row
            .get::<_, Option<String>>("parent_edge_b")?
            .map(SwitchEdgeId::new),
        created_at: Timestamp::from_millis(row.get("created_at")?),
        to_machine: row
            .get::<_, Option<String>>("to_machine")?
            .map(MachineId::new),
    })
}

/// Boxed rusqlite error for the API-level append-only guardrails.
fn box_error(message: &str) -> Box<dyn std::error::Error + Send + Sync> {
    Box::<dyn std::error::Error + Send + Sync>::from(message.to_owned())
}

/// Time-based id suffix with a same-millisecond disambiguator (a
/// burst of epochs/edges can share a millisecond).
fn time_suffix(now: Timestamp) -> u128 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = u128::from(COUNTER.fetch_add(1, Ordering::Relaxed));
    let millis = u128::from(now.millis().max(0).cast_unsigned()) % 1_000_000_000_000;
    millis * 1_000 + (seq % 1_000)
}
