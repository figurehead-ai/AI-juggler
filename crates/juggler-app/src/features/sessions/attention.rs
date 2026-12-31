//! Lifecycle forwarding: supervisor events applied to storage, and the
//! attention heuristics (AJ-E402).

use std::sync::Arc;

use juggler_core::model::{SessionId, SessionRecord, SessionStatus, Timestamp};
use juggler_core::storage::Storage;
use juggler_supervisor::LifecycleEvent;

use crate::error::{AppError, AppResult};
use crate::features::processes::running_model::detect_running_models;
use crate::features::sessions::read_model::{emit_sessions, is_active, live_stats_of};
use crate::state::AppState;

/// Applies a supervisor lifecycle event to storage (status transitions).
/// Returns the updated record when one matched.
#[allow(
    clippy::needless_pass_by_value,
    reason = "its signature as it was in commands.rs; AJ-E2017 moved it unchanged"
)]
pub fn apply_lifecycle_event(
    storage: &Storage,
    event: LifecycleEvent,
    stopped_by_user: bool,
    quota_blocked: Option<&juggler_core::model::AttentionReason>,
) -> Option<SessionRecord> {
    let stop = if stopped_by_user {
        Stop::ByYou
    } else {
        Stop::None
    };
    apply_lifecycle_event_as(storage, event, stop, quota_blocked)
}

/// Who stopped a session whose process ended: no one, the user's Stop, or
/// a switch (its work goes on in the session the switch started).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Nobody asked it to stop.
    None,
    /// The user's Stop.
    ByYou,
    /// A switch stopped it (`AppState::switch_stops`).
    BySwitch,
    /// AI Juggler stopped it because its start without a terminal failed
    /// (`AppState::failed_starts`): its conversation went to its terminal.
    FailedStart,
}

/// Beside the ending of a session stopped because its start without a
/// terminal failed (F-rc3f-3: it read "stopped by you").
pub const FAILED_START_WORDS: &str =
    "it couldn't start without a terminal, so AI Juggler stopped it";

/// [`apply_lifecycle_event`] with who stopped it: a switch's stop ends it
/// "stopped by the switch", never "stopped by you" (the rc27 P1 walk).
#[allow(clippy::needless_pass_by_value, reason = "as apply_lifecycle_event")]
pub fn apply_lifecycle_event_as(
    storage: &Storage,
    event: LifecycleEvent,
    stop: Stop,
    quota_blocked: Option<&juggler_core::model::AttentionReason>,
) -> Option<SessionRecord> {
    let stopped_by_user = stop != Stop::None;
    let session_id = match &event {
        LifecycleEvent::Started { session, .. }
        | LifecycleEvent::Exited { session, .. }
        | LifecycleEvent::HelperOrphaned { session, .. } => session,
    };
    let mut record = storage.sessions().get(session_id).ok()?;
    let mut ending = None;
    match event {
        // A start only moves a row that is still starting: one read after
        // the exit, or after attention was raised, is stale and must
        // never bring the row back to Running.
        LifecycleEvent::Started { .. } if record.status != SessionStatus::Starting => return None,
        LifecycleEvent::Started { .. } => {
            record.status = SessionStatus::Running;
            // A session brought back with room again keeps it.
            record.attention = record
                .attention
                .take()
                .filter(|reason| reason.rule == super::limits::ROOM_RULE);
        }
        // AJ-E504: helper-level delta — the SESSION record does not
        // change (the root still owns the row state); the Cleanup
        // Centre (AJ-E506) consumes these via the ledger.
        LifecycleEvent::HelperOrphaned { .. } => return None,
        LifecycleEvent::Exited { kind, .. } => {
            // AJ-E2311 item 1: a session already handed over (its
            // conversation went on in another session: Open in terminal,
            // a switch) stays so. Its process's end is the hand-over's,
            // never a "Finished" or "Stopped by you" of its own beside the
            // session it went on in.
            let handed_over = record.status == SessionStatus::HandedOver;
            let ended = if stopped_by_user {
                // The stop ladder (PTY exits surface kills as plain
                // non-zero codes) — user intent, not a failure.
                SessionStatus::Stopped
            } else if let Some(reason) = quota_blocked {
                // AJ-E405: non-zero exit with a rate-limit signature —
                // QuotaBlocked (immediate, no debounce) with the reason.
                record.attention = Some(reason.clone());
                SessionStatus::QuotaBlocked
            } else {
                match kind {
                    kind if kind.is_success() => SessionStatus::Finished,
                    juggler_supervisor::ExitKind::Signaled(_)
                    | juggler_supervisor::ExitKind::Unknown => SessionStatus::Stopped,
                    juggler_supervisor::ExitKind::Code(_) => SessionStatus::Failed,
                }
            };
            record.status = if handed_over {
                SessionStatus::HandedOver
            } else {
                ended
            };
            if record.status != SessionStatus::QuotaBlocked {
                record.attention = None;
            }
            // AJ-E1103: a signal nobody asked for is a crash.
            let outcome = match (ended, kind) {
                (SessionStatus::Finished, _) => "finished",
                (SessionStatus::Stopped, _) if stopped_by_user => "stopped",
                (
                    _,
                    juggler_supervisor::ExitKind::Signaled(_)
                    | juggler_supervisor::ExitKind::Unknown,
                ) => "crashed",
                _ => "failed",
            };
            crate::usage_stats::instance_ended(storage, &record, outcome);
            // A switch's stop still says so ("stopped by the switch").
            ending = if handed_over && stop != Stop::BySwitch {
                None
            } else {
                ending_of_exit(ended, kind, stop)
            };
        }
    }
    record.last_activity = Some(Timestamp::now());
    storage.sessions().update(&record).ok()?;
    // D-96 C: how it ended, in its history, from its process's own exit.
    if let Some((how, detail)) = ending {
        // AJ-E3704 G7: through the one helper, with what it left.
        let _ = super::ended::record(storage, &record.id, how, detail.as_deref());
    }
    Some(record)
}

/// D-96 C (AJ-E3307): how a session AI Juggler runs ended, from its
/// process's exit and the user's Stop — the only signals it has for a
/// terminal or driven session (Claude Code, Codex and every tool run in
/// its terminal alike): code 0 finished, another code an error, the
/// user's Stop "stopped by you", a signal nobody asked for a crash, and
/// so is an end nobody asked for that can't be read (a session picked up
/// after a restart: [`UNKNOWN_EXIT_WORDS`]). A limit's exit waits on the
/// user (`QuotaBlocked`): no ending yet.
#[must_use]
pub fn ending_of_exit(
    status: SessionStatus,
    kind: juggler_supervisor::ExitKind,
    stop: Stop,
) -> Option<(juggler_core::model::Ending, Option<String>)> {
    use juggler_core::model::Ending;
    if status == SessionStatus::QuotaBlocked {
        return None;
    }
    match stop {
        Stop::ByYou => return Some((Ending::StoppedByYou, None)),
        Stop::BySwitch => return Some((Ending::Switched, None)),
        Stop::FailedStart => return Some((Ending::Error, Some(FAILED_START_WORDS.to_owned()))),
        Stop::None => {}
    }
    Some(match kind {
        juggler_supervisor::ExitKind::Code(0) => (Ending::Finished, None),
        juggler_supervisor::ExitKind::Code(code) => {
            (Ending::Error, Some(format!("exit code {code}")))
        }
        juggler_supervisor::ExitKind::Signaled(signal) => (
            Ending::Crashed,
            signal.map(|signal| format!("signal {signal}")),
        ),
        juggler_supervisor::ExitKind::Unknown => {
            (Ending::Crashed, Some(UNKNOWN_EXIT_WORDS.to_owned()))
        }
    })
}

/// Beside the ending of a session picked up again after a restart whose
/// process then ended without a Stop: AI Juggler isn't that process's
/// parent, so its exit status can't be read.
pub const UNKNOWN_EXIT_WORDS: &str = "picked up after a restart: how it ended isn't known";

/// Records one heuristic transition (status + structured reason) and
/// returns the updated record. No action ever follows (SPEC §7).
pub fn apply_attention_transition(
    storage: &Storage,
    session: &SessionId,
    transition: &juggler_supervisor::AttentionTransition,
) -> Option<SessionRecord> {
    let mut record = storage.sessions().get(session).ok()?;
    let entered = record.status != transition.status;
    record.status = transition.status;
    record.attention = Some(transition.reason.clone());
    storage.sessions().update(&record).ok()?;
    if entered {
        crate::usage_stats::instance_state_entered(storage, &record);
    }
    Some(record)
}

/// Clears attention and returns the record to `Running` — the recovery
/// path (output resumed; AJ-E405 Req.5).
pub fn apply_attention_recovery(storage: &Storage, session: &SessionId) -> Option<SessionRecord> {
    let mut record = storage.sessions().get(session).ok()?;
    if !matches!(
        record.status,
        SessionStatus::Stuck | SessionStatus::WaitingUser | SessionStatus::QuotaBlocked
    ) {
        return None;
    }
    record.status = SessionStatus::Running;
    record.attention = None;
    record.last_activity = Some(Timestamp::now());
    storage.sessions().update(&record).ok()?;
    Some(record)
}

/// What the "probably stuck" rule (AJ-E405) reads of `record` at `now`:
/// its last output, CPU, transcript, prompt and whether its last turn
/// ended. `None` for one the rule leaves alone: ended, at its limit, its
/// state its tool's own (driven, or its hooks report), or its tool's own
/// screen question.
///
/// AJ-E2312 item 8 (SK48-7): a session picked up after a restart runs in
/// a terminal AI Juggler no longer reads, so no output ever arrives for
/// it, and the rule took "never produced output" as starting: it was never
/// "may be stuck", however long its turn hung. Its transcript's last write
/// is the last sign of it working.
fn heuristic_inputs(
    state: &Arc<AppState>,
    record: &SessionRecord,
    harness: Option<&juggler_core::model::HarnessId>,
    cpu_pct: Option<f64>,
    adopted: &[SessionId],
    now: i64,
) -> Option<juggler_supervisor::HeuristicInputs> {
    // AJ-E2302, 0.3: a driven session's or a limit's state is the tool's
    // (room again included: it waits at its limit's words until it
    // carries on).
    if !is_active(record.status)
        || record.status == SessionStatus::QuotaBlocked
        || super::limits::has_room(
            record.status,
            record.attention.as_ref().map(|reason| reason.rule.as_str()),
        )
        || state.runtime.is_exact(&record.id)
    {
        return None;
    }
    // Its tool's own screen question is [`screen_asks`]' to say and to
    // end; nothing here calls it stuck.
    if record
        .attention
        .as_ref()
        .is_some_and(|reason| reason.rule == TOOL_ASKS)
    {
        return None;
    }
    let transcript_mtime_ms = record.transcript_ref.as_ref().and_then(|tr| {
        std::fs::metadata(&tr.path)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|dur| i64::try_from(dur.as_millis()).unwrap_or_default())
    });
    let tail = state
        .supervisor
        .output_tail(&record.id, 2048)
        .unwrap_or_default();
    // A tool with no state reports says through its adapter whether its
    // last turn ended, from its own record (its store, event log or
    // rollout): then it waits for the person, however quiet.
    let turn_ended = waits_for_person(
        record.transcript_ref.is_some(),
        harness
            .and_then(|harness| state.registry.get(harness))
            .zip(record.transcript_ref.as_ref())
            .and_then(|(adapter, transcript)| adapter.last_turn(&transcript.path)),
    );
    // A picked-up session's output isn't read: its transcript's last
    // write is its last sign of work (none: it never worked, Starting).
    let last_output_ms = state.supervisor.last_output_ms(&record.id).or_else(|| {
        adopted
            .contains(&record.id)
            .then_some(transcript_mtime_ms)
            .flatten()
    });
    Some(juggler_supervisor::HeuristicInputs {
        last_output_ms,
        cpu_pct,
        transcript_mtime_ms,
        prompt_alive: juggler_supervisor::prompt_alive(&tail),
        turn_ended,
        now_ms: now,
    })
}

/// What the stuck rule reads (`heuristic_inputs`) for `session` at
/// `now_ms`, read as the heuristic tick reads them (the lab seeder's
/// checks, AJ-E2312 item 8); `None` when the rule leaves it alone or it
/// isn't found.
#[must_use]
pub fn heuristic_inputs_now(
    state: &Arc<AppState>,
    session: &SessionId,
    now_ms: i64,
) -> Option<juggler_supervisor::HeuristicInputs> {
    let (record, harness) = {
        let storage = state.storage.lock().ok()?;
        let record = storage.sessions().get(session).ok()?;
        let harness = storage
            .profiles()
            .get(&record.profile)
            .ok()
            .and_then(|profile| storage.accounts().get(&profile.account).ok())
            .map(|account| account.harness);
        (record, harness)
    };
    let cpu_pct = live_stats_of(state)
        .get(session.as_str())
        .and_then(|stats| stats.cpu_pct);
    let adopted = state.supervisor.alive_adopted_sessions();
    heuristic_inputs(state, &record, harness.as_ref(), cpu_pct, &adopted, now_ms)
}

/// One 15 s heuristic cycle (AJ-E405): evaluates every active Instance
/// against the supervisor's measured inputs and records + emits any
/// confirmed transitions. Purely passive — no action follows.
///
/// # Errors
///
/// Returns the typed [`AppError`] message on failure.
pub fn heuristic_tick(app: &tauri::AppHandle, state: &Arc<AppState>) -> AppResult<()> {
    // rc19: a session whose hooks never reported waits on its tool's own
    // screen (a picker, a question), never "Working".
    crate::features::runtime::reports::overdue_tick(state, Timestamp::now().millis());
    let engine = &state.heuristics;
    let live = live_stats_of(state);
    let mut entered = Vec::new();
    let mut recovered = false;
    {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        // AJ-E1004 Req.1: each Instance is judged against its Provider's
        // own no-output threshold when one is configured; its tool's
        // adapter says whether its last turn ended.
        let mut harness_of: std::collections::BTreeMap<String, juggler_core::model::HarnessId> =
            std::collections::BTreeMap::new();
        for account in storage.accounts().list()? {
            for recipe in storage.profiles().list_by_account(&account.id)? {
                harness_of.insert(recipe.id.to_string(), account.harness.clone());
            }
        }
        // AJ-E2312 item 8: sessions picked up after a restart, whose output
        // AI Juggler doesn't read (`heuristic_inputs`).
        let adopted = state.supervisor.alive_adopted_sessions();
        for record in storage.sessions().list(None)? {
            let harness = harness_of.get(record.profile.as_str());
            let cpu_pct = live
                .get(&record.id.to_string())
                .and_then(|stats| stats.cpu_pct);
            let now = Timestamp::now().millis();
            let Some(inputs) = heuristic_inputs(state, &record, harness, cpu_pct, &adopted, now)
            else {
                engine.forget(&record.id);
                continue;
            };
            let turn_ended = inputs.turn_ended;
            let provider_stuck_secs = harness
                .and_then(|harness| state.provider_stuck_secs.get(harness.as_str()))
                .copied();
            if let Some(transition) = engine.evaluate_for(&record.id, &inputs, provider_stuck_secs)
            {
                apply_attention_transition(&storage, &record.id, &transition);
                entered.push((record.id.to_string(), transition.status));
            } else if turn_ended && record.status == SessionStatus::Stuck {
                // Called stuck before its turn was seen to end: it is idle.
                engine.forget(&record.id);
                recovered |= apply_attention_recovery(&storage, &record.id).is_some();
            }
        }
    }
    // AJ-E1510: waiting or stuck, as a notification when asked for (and
    // what quiet hours held, once they end).
    for (session, status) in &entered {
        crate::features::notifications::session_status(state, session, status.as_str());
    }
    // 0.5.7: the same rule for every session, in a desktop app or a
    // terminal (the maintainer's ruling, 2026-12-06).
    for (key, status) in conversations_tick(state, Timestamp::now().millis()) {
        crate::features::notifications::session_status(state, &key, status);
    }
    // 0.3: open sessions at their limit, and marks whose reset passed.
    let limits_changed = crate::features::sessions::limits::tick(state);
    crate::features::notifications::show_due(state);
    if !entered.is_empty() || limits_changed || recovered {
        emit_sessions(app, state)?;
    }
    Ok(())
}

/// What the "probably stuck" rule (AJ-E405) reads of an open session the
/// conversation index holds (a `claude` in the user's terminal, a Claude
/// app or Codex session), by the rule a picked-up session is read by
/// (AJ-E2312 item 8): its output isn't read, so its transcript's last
/// write is its last sign of work; its tool's own state says whether a
/// turn runs (anything but `working`: it waits for the person, or asks);
/// `cpu_pct`, its process tree's CPU where the session has a process of
/// its own (a CLI app's), else unsampled (a desktop app's sessions share
/// the app's process), which never blocks the rule. `None` when it isn't
/// open or has no activity on record.
fn conversation_inputs(
    row: &crate::features::conversations::dto::ConversationInfo,
    cpu_pct: Option<f64>,
    now_ms: i64,
) -> Option<juggler_supervisor::HeuristicInputs> {
    if !crate::features::sessions::seen::open(row) {
        return None;
    }
    let last = row.last_activity_ms?;
    Some(juggler_supervisor::HeuristicInputs {
        last_output_ms: Some(last),
        cpu_pct,
        transcript_mtime_ms: Some(last),
        prompt_alive: false,
        turn_ended: row.state.as_deref() != Some("working"),
        now_ms,
    })
}

/// The CPU of each open CLI-app session's process tree, by the pid of the
/// process running it (the collector's trees, measured for This Mac).
fn cli_cpu(
    state: &AppState,
    rows: &[crate::features::conversations::dto::ConversationInfo],
) -> std::collections::HashMap<u32, f64> {
    let pids: Vec<u32> = rows
        .iter()
        .filter(|row| row.in_a_terminal())
        .filter_map(|row| row.pid)
        .collect();
    if pids.is_empty() {
        return std::collections::HashMap::new();
    }
    let Ok(collector) = state.resources.lock() else {
        return std::collections::HashMap::new();
    };
    let trees: Vec<juggler_supervisor::ObservedTree> = collector
        .observed_snapshot()
        .into_values()
        .chain(collector.observed_extra_snapshot().into_values())
        .collect();
    drop(collector);
    pids.into_iter()
        .filter_map(|pid| {
            let tree = trees.iter().find(|tree| tree.pids.contains(&pid))?;
            Some((pid, tree.stats.cpu_pct?))
        })
        .collect()
}

/// 0.5.7 (found on Dev): the CPU of each open session's own process tree
/// as the process graph last measured it, by the session's key: its
/// background builds and tests (cargo, rustc, a test runner) are its
/// children, so a session waiting between turns on its own jobs reads as
/// working, not stuck. A desktop app's session counts too when the app
/// runs it in a process of its own (the Claude app's Code tab does);
/// none for a session the graph doesn't hold.
fn tree_cpu(
    state: &AppState,
    rows: &[crate::features::conversations::dto::ConversationInfo],
) -> std::collections::HashMap<String, f64> {
    use crate::features::sessions::seen;
    let graph = state.processes.graph();
    if graph.built_ms == 0 {
        return std::collections::HashMap::new();
    }
    let by_id: std::collections::HashMap<(&str, &str), f64> = graph
        .apps
        .iter()
        .flat_map(|app| &app.sessions)
        .filter(|session| session.alive && !session.app_itself)
        .filter_map(|session| {
            Some((
                (session.account_id.as_deref()?, session.session_id.as_str()),
                session.rollup.cpu_pct,
            ))
        })
        .collect();
    rows.iter()
        .filter_map(|row| {
            let cpu = by_id.get(&(row.account_id.as_str(), row.id.as_str()))?;
            Some((seen::key_of(row), *cpu))
        })
        .collect()
}

/// 0.5.7 (the maintainer's ruling, 2026-12-06: every session alike): one
/// heuristic cycle over the open sessions the conversation index holds,
/// on the engine and thresholds AI Juggler's terminal's sessions are
/// judged by, each by its key. A confirmed state is kept by the engine
/// itself ([`conversation_stuck`]); a stuck one whose transcript moves
/// while its tool still says it works is working again, as a session
/// whose output resumes is. Returns what to tell, `(key, status)`.
fn conversations_tick(state: &Arc<AppState>, now_ms: i64) -> Vec<(String, &'static str)> {
    use crate::features::sessions::seen;
    let engine = &state.heuristics;
    let rows = seen::outside_open(state);
    let cpu = cli_cpu(state, &rows);
    let trees = tree_cpu(state, &rows);
    let mut told = Vec::new();
    let mut open = std::collections::HashSet::new();
    for row in &rows {
        let key = seen::key_of(row);
        let id = SessionId::new(key.as_str());
        let was = engine.confirmed(&id).is_some();
        let inputs = conversation_inputs(
            row,
            trees.get(&key).copied().or_else(|| {
                row.pid
                    .filter(|_| row.in_a_terminal())
                    .and_then(|pid| cpu.get(&pid).copied())
            }),
            now_ms,
        );
        let Some(inputs) = inputs else {
            engine.forget(&id);
            continue;
        };
        open.insert(key.clone());
        let provider_stuck_secs = state.provider_stuck_secs.get(row.tool.as_str()).copied();
        if let Some(transition) = engine.evaluate_for(&id, &inputs, provider_stuck_secs) {
            if transition.status == SessionStatus::Stuck {
                told.push((key, "stuck"));
            }
        } else if was && engine.confirmed(&id).is_none() && !inputs.turn_ended {
            // Its transcript moved and it still works: working again.
            told.push((key, "running"));
        }
    }
    // The ones that closed: their state goes with them (the engine holds
    // AI Juggler's terminal's sessions too; only keys the index knows are
    // looked at).
    let tracked = engine.tracked();
    let closed = seen::outside_of(
        state,
        tracked
            .iter()
            .map(SessionId::as_str)
            .filter(|id| !open.contains(*id)),
    );
    for key in closed.keys() {
        engine.forget(&SessionId::new(key.as_str()));
    }
    told
}

/// Whether the session the conversation index holds under `key` is
/// "probably stuck" now, by `conversations_tick`'s last cycle: what a
/// list of what needs the user (Needs you, the rail) reads for it, as it
/// reads an AI Juggler session's status.
#[must_use]
pub fn conversation_stuck(state: &AppState, key: &str) -> bool {
    state.heuristics.confirmed(&SessionId::new(key)) == Some(SessionStatus::Stuck)
}

/// Every conversation-index session "probably stuck" now, by its key
/// ([`conversation_stuck`] for all at once); `None` when the verdicts
/// can't be read: not known, which Needs you never reads as "none".
#[must_use]
pub fn stuck_verdicts(state: &AppState) -> Option<std::collections::HashSet<String>> {
    state
        .heuristics
        .confirmed_as(SessionStatus::Stuck)
        .map(|sessions| {
            sessions
                .into_iter()
                .map(|session| session.to_string())
                .collect()
        })
}

/// Whether a session with no state reports waits for the person rather
/// than works: its tool's own record says its last turn ended, or it has
/// no conversation recorded yet (`None`), so no turn has started (rc27
/// live pass 2: a fresh OpenCode session idle at its prompt for two
/// minutes read "Probably stuck" and counted as needing you). `linked`:
/// a conversation is recorded; `last_turn`, its last turn as its adapter
/// reads it.
fn waits_for_person(linked: bool, last_turn: Option<juggler_adapter::live::TailTurn>) -> bool {
    !linked || last_turn == Some(juggler_adapter::live::TailTurn::Ended)
}

/// How much of a session's output its tool's screen question is read
/// from ([`screen_asks`]).
const SCREEN_TAIL: usize = 8192;

/// The rc27 P1 walk: a switch's Codex in its terminal sat at its own
/// "Trust this folder?" and read Working; the 120 s prompt rule said so
/// only later. A session whose tool sends no state reports and whose
/// fresh output (`sessions`) ends on a question its adapter knows
/// (`ToolConfig::screen_ask`) asks you at once, with the question as its
/// words (`tool_asks`, as a tool's own ask reads); once the screen moves
/// on, it works again. Returns the sessions whose status changed.
pub fn screen_asks(
    state: &Arc<AppState>,
    sessions: &[SessionId],
) -> Vec<(SessionId, SessionStatus)> {
    let mut changed = Vec::new();
    for session in sessions {
        if state.runtime.is_exact(session) {
            continue;
        }
        let Ok(storage) = state.storage.lock() else {
            break;
        };
        let Some(adapter) = adapter_of(&storage, state, session) else {
            continue;
        };
        let tail = state
            .supervisor
            .output_tail(session, SCREEN_TAIL)
            .unwrap_or_default();
        let asked = adapter.screen_ask(&tail);
        if let Some(status) = apply_screen_ask(
            &storage,
            session,
            asked.as_deref(),
            Timestamp::now().millis(),
        ) {
            state.heuristics.forget(session);
            changed.push((session.clone(), status));
        }
    }
    if !changed.is_empty() {
        state.runtime.mark_needs_changed();
    }
    changed
}

/// The adapter of `session`'s tool, through its launch settings' folder.
fn adapter_of(
    storage: &Storage,
    state: &AppState,
    session: &SessionId,
) -> Option<juggler_adapter::SharedAdapter> {
    let record = storage.sessions().get(session).ok()?;
    let profile = storage.profiles().get(&record.profile).ok()?;
    let account = storage.accounts().get(&profile.account).ok()?;
    state.registry.get(&account.harness)
}

/// The rule a tool's own question reads under (`runtime::driver`'s too).
const TOOL_ASKS: &str = "tool_asks";

/// [`screen_asks`] for one session: `asked`, the question its screen shows
/// now (`None`: none). An open session asking takes it as its ask; one
/// whose screen question was answered works again. Returns its new status
/// when it changed.
pub fn apply_screen_ask(
    storage: &Storage,
    session: &SessionId,
    asked: Option<&str>,
    now_ms: i64,
) -> Option<SessionStatus> {
    let mut record = storage.sessions().get(session).ok()?;
    let ours = record.status == SessionStatus::WaitingUser
        && record
            .attention
            .as_ref()
            .is_some_and(|reason| reason.rule == TOOL_ASKS);
    match asked {
        Some(question)
            if matches!(
                record.status,
                SessionStatus::Starting | SessionStatus::Running | SessionStatus::Stuck
            ) || (record.status == SessionStatus::WaitingUser && !ours) =>
        {
            record.status = SessionStatus::WaitingUser;
            record.attention = Some(juggler_core::model::AttentionReason {
                rule: TOOL_ASKS.into(),
                inputs: vec![question.to_owned()],
                since_ms: now_ms,
            });
        }
        None if ours => {
            record.status = SessionStatus::Running;
            record.attention = None;
        }
        _ => return None,
    }
    record.last_activity = Some(Timestamp::now());
    storage.sessions().update(&record).ok()?;
    crate::usage_stats::instance_state_entered(storage, &record);
    Some(record.status)
}

/// Event-driven recovery drain (Req.5, <300 ms): every session with
/// fresh output that currently sits in a heuristic state returns to
/// `Running` and the UI is told immediately.
///
/// # Errors
///
/// Returns the typed [`AppError`] message on failure.
pub fn attention_recovery_drain(app: &tauri::AppHandle, state: &Arc<AppState>) -> AppResult<()> {
    let mut changed = false;
    let drained: Vec<SessionId> = state.supervisor.drain_activity();
    for session in &drained {
        changed |= crate::features::sessions::limits::output_moved(state, session);
        if let Some(running) = state.heuristics.recover(session) {
            debug_assert_eq!(running, SessionStatus::Running);
            {
                let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
                if apply_attention_recovery(&storage, session).is_some() {
                    changed = true;
                }
            }
            crate::features::notifications::session_status(state, session.as_str(), "running");
        }
    }
    // The rc27 P1 walk: a tool's own screen question asks at once.
    for (session, status) in screen_asks(state, &drained) {
        changed = true;
        crate::features::notifications::session_status(state, session.as_str(), status.as_str());
    }
    if changed {
        emit_sessions(app, state)?;
    }
    // AJ-E412 Req.2: the same fresh-output signal drives transcript
    // tail-scans for the running model (only the active Instances) —
    // the event path keeps the <300 ms budget; `detect_running_models`
    // emits `sessions_updated` itself when a model changed.
    if !drained.is_empty() {
        detect_running_models(app, state, Some(&drained));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::waits_for_person;
    use juggler_adapter::live::TailTurn;
    use juggler_core::model::SessionId;
    use juggler_supervisor::{HeuristicEngine, HeuristicInputs, HeuristicThresholds};

    /// rc27 live pass 2: a fresh OpenCode session idle at its prompt for
    /// about two minutes read "Probably stuck". No conversation recorded
    /// yet means no turn has started: it waits, however quiet.
    #[test]
    fn a_session_with_no_turn_yet_waits_and_is_never_stuck() {
        assert!(waits_for_person(false, None), "no conversation yet");
        assert!(waits_for_person(true, Some(TailTurn::Ended)));
        assert!(!waits_for_person(true, Some(TailTurn::Running)));
        assert!(!waits_for_person(true, None), "a record it can't read");
        let engine = HeuristicEngine::new(HeuristicThresholds::default());
        let session = SessionId::new("sess-fresh");
        let quiet = |now_ms: i64| HeuristicInputs {
            last_output_ms: Some(0),
            cpu_pct: Some(0.0),
            transcript_mtime_ms: None,
            prompt_alive: false,
            turn_ended: waits_for_person(false, None),
            now_ms,
        };
        // Long past the threshold and its debounce: still nothing.
        for minutes in [10, 11, 12, 30] {
            assert_eq!(engine.evaluate(&session, &quiet(minutes * 60_000)), None);
        }
    }
}

#[cfg(test)]
mod every_session_tests {
    use super::*;
    use crate::features::conversations::scan::State;
    use crate::features::sessions::seen;

    /// 0.5.7 (found on Dev: "0.5.1: finish the batch and ship to Nightly
    /// looks stuck" while it waited between turns on its own builds). A
    /// quiet session whose own process tree works (cargo, rustc, tests
    /// are its children) is working, in a terminal or a desktop app; once
    /// its tree goes quiet too, it can be stuck.
    #[test]
    fn a_session_busy_with_its_own_builds_is_never_stuck() {
        use crate::features::processes::model::{AppNode, Graph, Rollup, tests_support};
        let dir = tempfile::tempdir().unwrap();
        let (state, _, now) = crate::test_support::with_own_session(dir.path(), 10 * 60_000);
        crate::test_support::own_session_is(&state, "acct-work", State::Working);
        let key = seen::source_key("acct-work", "c-1");
        let graph = |cpu: f64, at: i64| Graph {
            apps: vec![AppNode {
                key: "a:claude".to_owned(),
                app_id: None,
                name: "Claude".to_owned(),
                pid: None,
                ours: false,
                kind: Some("desktop".to_owned()),
                sessions: vec![crate::features::processes::model::SessionNode {
                    session_id: "c-1".to_owned(),
                    account_id: Some("acct-work".to_owned()),
                    rollup: Rollup {
                        cpu_pct: cpu,
                        ..Rollup::default()
                    },
                    ..tests_support::session("claude-code", "c-1", 990_201, true)
                }],
                rollup: Rollup::default(),
            }],
            built_ms: at,
            ..Graph::default()
        };
        state.processes.set_graph_for_test(graph(180.0, now));
        for later in [0, 31_000, 5 * 60_000] {
            assert!(
                conversations_tick(&state, now + later).is_empty(),
                "its builds run: working"
            );
            assert!(!conversation_stuck(&state, &key));
        }
        state
            .processes
            .set_graph_for_test(graph(0.5, now + 6 * 60_000));
        assert!(
            conversations_tick(&state, now + 6 * 60_000).is_empty(),
            "a candidate first"
        );
        assert_eq!(
            conversations_tick(&state, now + 6 * 60_000 + 31_000),
            [(key.clone(), "stuck")],
            "quiet and idle: stuck"
        );
    }

    /// 2026-12-06 ruling: "Probably stuck" for a session in the user's
    /// own terminal or desktop app by the rule AI Juggler's terminal's
    /// sessions are judged by: working, its transcript quiet past the
    /// threshold, confirmed after the debounce gap, told once; its turn
    /// ending clears it; nothing is kept once it closes.
    #[test]
    fn a_session_in_the_users_own_apps_can_be_probably_stuck() {
        let dir = tempfile::tempdir().unwrap();
        let (state, _, now) = crate::test_support::with_own_session(dir.path(), 10 * 60_000);
        let look = |now: State| crate::test_support::own_session_is(&state, "acct-work", now);
        let key = seen::source_key("acct-work", "c-1");
        look(State::Working);
        // A desktop app's session reads by the same rule: only its CPU is
        // the app's, so unsampled.
        let row = seen::outside_open(&state).remove(0);
        let mut in_an_app = row.clone();
        in_an_app.places[0].kind = Some("desktop".into());
        assert!(!in_an_app.in_a_terminal());
        assert_eq!(
            conversation_inputs(&row, None, now),
            conversation_inputs(&in_an_app, None, now)
        );
        assert!(conversation_inputs(&row, None, now).is_some_and(|inputs| !inputs.turn_ended));

        assert!(
            conversations_tick(&state, now).is_empty(),
            "a candidate first"
        );
        assert!(!conversation_stuck(&state, &key));
        assert_eq!(
            conversations_tick(&state, now + 31_000),
            [(key.clone(), "stuck")]
        );
        assert!(conversation_stuck(&state, &key));
        assert!(
            conversations_tick(&state, now + 60_000).is_empty(),
            "told once"
        );
        // Its turn ends: it waits for the person, not stuck.
        look(State::Idle);
        assert!(conversations_tick(&state, now + 90_000).is_empty());
        assert!(!conversation_stuck(&state, &key));
        // It closes: nothing is kept for it.
        look(State::Working);
        let _ = conversations_tick(&state, now + 120_000);
        crate::test_support::live_look(&state, &[]);
        let _ = conversations_tick(&state, now + 150_000);
        assert!(
            !state
                .heuristics
                .tracked()
                .contains(&SessionId::new(key.as_str()))
        );
    }
}
