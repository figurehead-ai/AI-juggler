//! The sessions' read model (AJ-E401): the working set, each row's join, and
//! the events that tell the UI it changed.

use std::sync::Arc;

use juggler_core::model::{AccountId, SessionRecord, SessionStatus, Timestamp};
use juggler_core::storage::Storage;

use crate::commands::now_millis;
use crate::error::{AppError, AppResult};
use crate::events::{AppEvent, EmitEvent as _};
use crate::features::sessions::dto::{
    AttentionInfo, ContinuesInfo, EndingInfo, InstanceInfo, InstanceQuotaInfo,
    InstanceResourcesInfo, NeedsAttention, QuotaSnapshotInfo, TokenCountsInfo,
};
use crate::state::AppState;

/// Deprecated alias (one version). AJ-E107.
pub type SessionInfo = InstanceInfo;

/// Tells the UI the sessions changed; it reads its lists again (0.1.5
/// review: this sent every session ever run, built twice, on each change).
///
/// # Errors
///
/// Never fails; the result type matches its callers'.
pub fn emit_sessions(app: &tauri::AppHandle, state: &Arc<AppState>) -> AppResult<()> {
    crate::features::relations::changed(state, crate::features::relations::Change::SessionsUpdated);
    crate::features::quality::settle_soon(state); // AJ-E2903: keep the ended ones' figures
    app.emit_event(AppEvent::SessionsUpdated, ());
    Ok(())
}

/// The working set's ended sessions: every one of the last day (the
/// rail's "ended today" counts), and the newest this many of the last
/// [`RECENT_ENDED_MS`]; History pages the rest.
pub const RECENT_ENDED: usize = 200;

/// How far back the working set's ended sessions go.
pub const RECENT_ENDED_MS: i64 = 7 * DAY_MS;

/// One day: everything active within it is in the working set.
pub const DAY_MS: i64 = 24 * 3_600_000;

/// The sessions the app's lists hold: every open or pinned one and the
/// recent ended ones ([`RECENT_ENDED`]), never the whole history.
///
/// # Errors
///
/// Storage errors.
pub fn working_records(storage: &Storage) -> AppResult<Vec<SessionRecord>> {
    Ok(storage.sessions().working_set(
        now_millis() - DAY_MS,
        now_millis() - RECENT_ENDED_MS,
        RECENT_ENDED,
    )?)
}

/// How old the collector's stats may be before a reader samples again
/// itself (AJ-E805, 0.4.5 idle CPU). The app's 2 s tick keeps them younger,
/// so the readers (the 5 s emission, the 15 s heuristics, every list the
/// window asks for) read what that tick sampled. Each used to run a whole
/// tick of its own: the process table read again, the zombies' `ps`, the
/// reconcile, the ports, several times every few seconds. A caller with no
/// tick running (a tool, a test) still gets a fresh sample.
pub(crate) const STATS_FRESH_MS: i64 = 3_000;

/// The live process stats of every supervised session, as the last tick
/// sampled them (sampled now when no tick ran within [`STATS_FRESH_MS`]);
/// locks only the collector, never together with the storage lock.
pub(crate) fn live_stats_of(state: &Arc<AppState>) -> LiveStatsMap {
    let Ok(mut collector) = state.resources.lock() else {
        // Poisoned collector: report nothing rather than fabricated zeros.
        return LiveStatsMap::new();
    };
    let age = now_millis().saturating_sub(collector.work().last_tick_ms);
    let sampled = if age <= STATS_FRESH_MS {
        collector.stats_snapshot()
    } else {
        collector.refresh(&state.supervisor)
    };
    sampled
        .into_iter()
        .map(|(session, stats)| (session.to_string(), stats))
        .collect()
}

/// Emits the 5 s resource delta (I-07/I-08) on `session://resources`:
/// one coalesced payload per tick carrying every active Instance, and no
/// emission at all while nothing is live (idle costs zero wakeups for
/// the UI, AJ-E401 Req.4).
///
/// # Errors
///
/// Returns the typed [`AppError`] message on failure.
pub fn emit_resources(app: &tauri::AppHandle, state: &Arc<AppState>) -> AppResult<()> {
    let live = live_stats_of(state);
    let payload: Vec<InstanceResourcesInfo> = active_records(state)?
        .into_iter()
        .filter_map(|record| {
            // Unsampled rows are omitted — the UI keeps its honest
            // `null` instead of inheriting a zero.
            let sample = live.get(&record.id.to_string()).copied()?;
            Some(InstanceResourcesInfo {
                id: record.id.to_string(),
                cpu_pct: sample.cpu_pct,
                rss_bytes: Some(sample.rss_bytes),
                child_count: Some(sample.child_count),
            })
        })
        .collect();
    crate::usage_stats::resources_sampled(&payload);
    if payload.is_empty() {
        return Ok(());
    }
    app.emit_event(AppEvent::SessionsResources, payload);
    Ok(())
}

/// The sessions that are active now (the ticks' payloads).
fn active_records(state: &Arc<AppState>) -> AppResult<Vec<juggler_core::model::InstanceRecord>> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    Ok(storage
        .sessions()
        .list(None)?
        .into_iter()
        .filter(|record| is_active(record.status))
        .collect())
}

/// Emits the 30 s quota delta (I-05) on `session://quota`: one coalesced
/// payload per tick; per-Instance `quota` is `null` until a feed exists
/// (the two-clock engine, AJ-E606+, populates it later — the tick itself
/// is the contract this task ships).
///
/// # Errors
///
/// Returns the typed [`AppError`] message on failure.
pub fn emit_quota(app: &tauri::AppHandle, state: &Arc<AppState>) -> AppResult<()> {
    let payload: Vec<InstanceQuotaInfo> = active_records(state)?
        .into_iter()
        .map(|record| InstanceQuotaInfo {
            id: record.id.to_string(),
            quota: quota_snapshot_of(&record.usage),
        })
        .collect();
    if payload.is_empty() {
        return Ok(());
    }
    app.emit_event(AppEvent::SessionsQuota, payload);
    Ok(())
}

/// Live supervisor stats keyed by Instance id (empty until the collector
/// has sampled; historical rows never have entries).
pub type LiveStatsMap = std::collections::HashMap<String, juggler_supervisor::LiveProcessStats>;

/// I-05 conversion shared by the row payload and the 30 s quota tick.
fn quota_snapshot_of(usage: &juggler_core::model::UsageSnapshot) -> Option<QuotaSnapshotInfo> {
    usage.window.map(|window| QuotaSnapshotInfo {
        used_percentage: window.used_percentage,
        resets_at_ms: window.resets_at.map(Timestamp::millis),
        confidence: confidence_name(usage.confidence).to_string(),
    })
}

/// Wire name for a usage-confidence level (SPEC §6 honesty rule).
pub(crate) fn confidence_name(confidence: juggler_core::model::Confidence) -> &'static str {
    match confidence {
        juggler_core::model::Confidence::Measured => "measured",
        juggler_core::model::Confidence::Computed => "computed",
        juggler_core::model::Confidence::Estimated => "estimated",
    }
}

/// Wire value for the I-10 attention reason derived from lifecycle status
/// (AJ-E405 replaces the derivation with structured heuristic reasons),
/// and its rule: a limit that has reset since is no limit any more
/// (AJ-E2312 1: every view reads this one word for it).
fn needs_attention_of(status: SessionStatus, rule: Option<&str>) -> Option<NeedsAttention> {
    match status {
        SessionStatus::WaitingUser => Some(NeedsAttention::WaitingUser),
        SessionStatus::Stuck => Some(NeedsAttention::Stuck),
        SessionStatus::QuotaBlocked if rule == Some(super::limits::RESET_RULE) => {
            Some(NeedsAttention::LimitReset)
        }
        // Open, and its limit reset since it stopped there: room again.
        status if super::limits::has_room(status, rule) => Some(NeedsAttention::LimitReset),
        SessionStatus::QuotaBlocked => Some(NeedsAttention::QuotaBlocked),
        SessionStatus::Failed => Some(NeedsAttention::Failed),
        SessionStatus::Starting
        | SessionStatus::Running
        | SessionStatus::Finished
        | SessionStatus::Stopped
        | SessionStatus::HandedOver => None,
    }
}

/// D-96 C (AJ-E3307): an ended row's `ending` — how it ended, in the
/// window's word (`finished` | `error` | `stopped` | `crashed`): its
/// recorded ending (its process's exit or the user's Stop,
/// `attention::ending_of_exit`), else what its status alone says for
/// certain — Finished is a zero exit, Failed a non-zero one or a start
/// that failed — except a run AI Juggler's own crash ended (nothing said
/// how). Stopped and handed over say nothing alone (a Stop, a signal, AI
/// Juggler closing): none, "Ended". Only once it has ended: a session
/// resumed under its id runs again, its last ending history then.
fn ending_of(
    endings: &std::collections::BTreeMap<String, (juggler_core::model::Ending, Option<String>)>,
    record: &SessionRecord,
) -> Option<EndingInfo> {
    use juggler_core::model::Ending;
    if !is_terminal(record.status) {
        return None;
    }
    let ours_crashed = record.attention.as_ref().is_some_and(|attention| {
        attention.rule == crate::features::app::crash::QUIT_UNEXPECTEDLY_RULE
    });
    let recorded = endings.get(record.id.as_str());
    let how = recorded.map(|(how, _)| *how).or(match record.status {
        SessionStatus::Finished => Some(Ending::Finished),
        SessionStatus::Failed if !ours_crashed => Some(Ending::Error),
        _ => None,
    })?;
    Some(EndingInfo {
        how: how.as_str().to_owned(),
        detail: recorded.and_then(|(_, detail)| detail.clone()),
    })
}

/// A terminal status: the process is gone, so nothing about it is live.
pub(crate) fn is_terminal(status: SessionStatus) -> bool {
    matches!(
        status,
        SessionStatus::Finished
            | SessionStatus::Stopped
            | SessionStatus::Failed
            | SessionStatus::HandedOver
    )
}

/// An active status: the row carries live-state expectations (resource
/// ticks and quota ticks only ever emit for these).
pub(crate) fn is_active(status: SessionStatus) -> bool {
    !is_terminal(status)
}

/// Resolves the account/provider join for one Instance row. When the
/// launch-recipe or account row is gone (defensive only — storage FKs
/// prevent it today), the Provider and label degrade to a generic
/// `unknown` marker, never a blank string, and the account id to `null`.
pub(crate) fn resolved_join(
    recipe_index: &std::collections::BTreeMap<String, (String, String, Option<String>)>,
    account_index: &std::collections::BTreeMap<String, (String, String)>,
    recipe_id: &str,
) -> (Option<String>, String, String, Option<String>) {
    let (account_id, provider, model) = recipe_index.get(recipe_id).cloned().unwrap_or_default();
    let account_label = account_index
        .get(&account_id)
        .map_or_else(|| "unknown".to_string(), |(label, _)| label.clone());
    let provider = if provider.is_empty() {
        "unknown".to_string()
    } else {
        provider
    };
    (
        if account_id.is_empty() {
            None
        } else {
            Some(account_id)
        },
        account_label,
        provider,
        model,
    )
}

/// AJ-E412 Req.1 classification: the I-03 display model prefers the
/// OBSERVED running model over the launch intent; the source names how
/// it is known (`in-session` = observed drift from the overlay).
pub(crate) fn display_model(
    running: Option<&juggler_core::model::RunningModel>,
    launch: Option<&String>,
) -> (Option<String>, String) {
    let observed = running.map(|entry| entry.model.clone());
    let source = match (&observed, launch) {
        (Some(running_model), Some(launch_model)) if running_model != launch_model => "in-session",
        (Some(_), _) => "transcript",
        (None, Some(_)) => "launch",
        (None, None) => "unknown",
    };
    (observed.or_else(|| launch.cloned()), source.to_string())
}

/// Per-Provider desktop isolation claims (AJ-E413 Req.1): provider id →
/// the label shown verbatim on that provider's desktop Instances.
/// Providers without a desktop app contribute nothing.
pub(crate) fn desktop_isolation_labels(
    registry: &juggler_adapter::AdapterRegistry,
) -> std::collections::BTreeMap<String, String> {
    registry
        .ids()
        .into_iter()
        .filter_map(|harness| {
            registry
                .get(&harness)
                .and_then(|adapter| adapter.desktop_isolation_label())
                .map(|label| (harness.to_string(), label.to_string()))
        })
        .collect()
}

/// Session rows with denormalized account/provider joins and the full
/// I-01..I-11 read model (AJ-E401). One storage pass per collection
/// (accounts, launch settings, instances) joined in memory — no per-row
/// storage reads; absent values serialise as `null`, never `0` or `""`.
/// Test/inspection surface: session rows with an empty live-stats map.
///
/// # Errors
///
/// Returns the typed [`AppError`] message on storage failures.
pub fn session_infos_snapshot(storage: &Storage) -> AppResult<Vec<InstanceInfo>> {
    session_infos(
        storage,
        &LiveStatsMap::new(),
        &std::collections::BTreeMap::new(),
        &[],
    )
}

/// 0.5.2 G73: whether a session is working now as the rail reads it
/// (`sessionItem`, `sessionState`): open (starting or running), needing
/// nothing by Home's one rule (`needs::session_kind`), and its tool's own
/// word, when it says a state the rail knows, "working". A running session whose turn ended
/// (its hooks or transcript say idle, or done) isn't: Home's Running chip
/// counted it while the rail read it Idle.
#[must_use]
pub fn working_now(row: &InstanceInfo) -> bool {
    matches!(row.status.as_str(), "starting" | "running")
        && crate::features::notifications::needs::session_kind(row).is_none()
        && row
            .runtime
            .as_ref()
            .and_then(|runtime| runtime.state.as_deref())
            .is_none_or(|state| !matches!(state, "idle" | "done_review" | "asks_you" | "ended"))
}

/// account id → (label, provider).
pub(crate) type AccountIndex = std::collections::BTreeMap<String, (String, String)>;

/// launch-recipe id → (account id, provider, overlay model).
pub(crate) type RecipeIndex = std::collections::BTreeMap<String, (String, String, Option<String>)>;

/// Join indexes for the read model: account id → (label, provider) and
/// launch-recipe id → (account id, provider, overlay model). One
/// storage pass per collection, joined in memory — no per-row reads.
///
/// # Errors
///
/// Returns the typed [`AppError`] message on storage failures.
pub(crate) fn session_join_indexes(storage: &Storage) -> AppResult<(AccountIndex, RecipeIndex)> {
    // AJ-E1501: a removed account's sessions keep its name, marked.
    let removed = storage.accounts().removed_ids()?;
    let account_index: AccountIndex = storage
        .accounts()
        .list_all()?
        .into_iter()
        .map(|account| {
            let label = if removed.contains(account.id.as_str()) {
                format!("{} (removed app)", account.label)
            } else {
                account.label
            };
            (account.id.to_string(), (label, account.harness.to_string()))
        })
        .collect();
    let mut recipe_index: RecipeIndex = std::collections::BTreeMap::new();
    for (account_id, (_, harness)) in &account_index {
        // D-60: removed launch settings too, so their sessions keep a name.
        for recipe in storage
            .profiles()
            .list_all_by_account(&AccountId::new(account_id.as_str()))?
        {
            recipe_index.insert(
                recipe.id.to_string(),
                (
                    recipe.account.to_string(),
                    harness.clone(),
                    recipe.settings_overlay.model,
                ),
            );
        }
    }
    Ok((account_index, recipe_index))
}

/// AJ-E1502: a session's label, from the marks.
pub(crate) fn label_of(marks: &juggler_core::storage::SessionMarks, id: &str) -> Option<String> {
    marks.get(id).and_then(|(label, _)| label.clone())
}

/// AJ-E1502: whether a session is pinned (absent when not).
fn pinned_of(marks: &juggler_core::storage::SessionMarks, id: &str) -> Option<bool> {
    marks.get(id).and_then(|(_, pinned)| pinned.map(|_| true))
}

/// Measured token counts for the wire; all-zero means unmeasured (null).
pub(crate) fn tokens_info(t: juggler_core::model::TokenCounts) -> Option<TokenCountsInfo> {
    (t != juggler_core::model::TokenCounts::default()).then_some(TokenCountsInfo {
        input: t.input,
        output: t.output,
        cache_read: t.cache_read,
        cache_write: t.cache_write,
        reasoning: t.reasoning,
    })
}

pub(crate) fn session_infos(
    storage: &Storage,
    live: &LiveStatsMap,
    desktop_labels: &std::collections::BTreeMap<String, String>,
    adopted_ids: &[juggler_core::model::SessionId],
) -> AppResult<Vec<InstanceInfo>> {
    let records = storage.sessions().list(None)?;
    session_infos_for(storage, records, live, desktop_labels, adopted_ids)
}

/// Everything a row joins besides its own record, read once per call.
struct RowJoins<'a> {
    account_index: AccountIndex,
    recipe_index: RecipeIndex,
    identities: std::collections::HashMap<String, juggler_core::storage::IdentityAssertion>,
    parked: std::collections::BTreeMap<String, (Option<i64>, String)>,
    lifecycle: std::collections::BTreeMap<String, (String, i64)>,
    endings: std::collections::BTreeMap<String, (juggler_core::model::Ending, Option<String>)>,
    marks: juggler_core::storage::SessionMarks,
    launched: std::collections::HashMap<String, String>,
    live: &'a LiveStatsMap,
    desktop_labels: &'a std::collections::BTreeMap<String, String>,
    adopted_ids: &'a [juggler_core::model::SessionId],
    arrivals:
        std::collections::HashMap<juggler_core::model::SessionId, juggler_core::storage::Arrival>,
    went_on: std::collections::HashMap<String, String>,
}

impl RowJoins<'_> {
    /// SK-11: the session a switch carried this one's conversation from.
    fn continues(&self, id: &juggler_core::model::SessionId) -> Option<ContinuesInfo> {
        let arrival = self.arrivals.get(id)?;
        let account_id = arrival.from_account.to_string();
        Some(ContinuesInfo {
            session_id: arrival.from_session.as_ref().map(ToString::to_string),
            account_label: self
                .account_index
                .get(&account_id)
                .map_or_else(|| account_id.clone(), |(label, _)| label.clone()),
            account_id,
            provider: arrival.from_provider.to_string(),
            conversation_id: arrival.from_native_id.clone(),
        })
    }

    /// The identity assertion's state and label (both null when none).
    /// SK-16: a label recorded before 0.4.7 can hold an organisation
    /// named after its email in full, so every email in it is masked.
    fn identity(&self, id: &str) -> (Option<String>, Option<String>) {
        self.identities.get(id).map_or((None, None), |assertion| {
            (
                Some(assertion.state.clone()),
                assertion
                    .label
                    .as_deref()
                    .map(juggler_adapter::identity::mask_emails_in),
            )
        })
    }

    /// The parked confidence and when its limit resets.
    fn parked(&self, id: &str) -> (Option<String>, Option<i64>) {
        self.parked
            .get(id)
            .map_or((None, None), |(at, confidence)| {
                (Some(confidence.clone()), *at)
            })
    }

    /// The latest lifecycle event and when it happened.
    fn lifecycle(&self, id: &str) -> (Option<String>, Option<i64>) {
        self.lifecycle
            .get(id)
            .map_or((None, None), |(event, at)| (Some(event.clone()), Some(*at)))
    }

    /// The measured process stats of a live session; none once it ended.
    fn stats(&self, record: &SessionRecord) -> Option<juggler_supervisor::LiveProcessStats> {
        if is_terminal(record.status) {
            return None;
        }
        self.live
            .get(&record.id.to_string())
            .copied()
            .and_then(juggler_supervisor::LiveProcessStats::measured)
    }
}

/// [`session_infos`] for some sessions only (a page of them).
pub(crate) fn session_infos_for(
    storage: &Storage,
    records: Vec<SessionRecord>,
    live: &LiveStatsMap,
    desktop_labels: &std::collections::BTreeMap<String, String>,
    adopted_ids: &[juggler_core::model::SessionId],
) -> AppResult<Vec<InstanceInfo>> {
    let (account_index, recipe_index) = session_join_indexes(storage)?;
    let mut joins = RowJoins {
        account_index,
        recipe_index,
        identities: storage.identity().latest_by_session().unwrap_or_default(),
        parked: crate::parked::parked_index(storage),
        lifecycle: storage.sessions().lifecycle_latest().unwrap_or_default(),
        endings: storage.sessions().endings().unwrap_or_default(),
        marks: storage.sessions().marks().unwrap_or_default(),
        launched: storage.apps().session_apps().unwrap_or_default(),
        live,
        desktop_labels,
        adopted_ids,
        arrivals: storage.switch_graph().arrivals().unwrap_or_default(),
        went_on: std::collections::HashMap::new(),
    };
    joins.went_on = went_on_of(&records, &joins.recipe_index);
    Ok(records
        .into_iter()
        .map(|record| session_info_of(&mut joins, &record))
        .collect())
}

/// One row of the wire type: the record, a line a field, and its joins.
fn session_info_of(joins: &mut RowJoins<'_>, record: &SessionRecord) -> InstanceInfo {
    let id = record.id.as_str();
    let (account_id, account_label, provider, launch_model) = resolved_join(
        &joins.recipe_index,
        &joins.account_index,
        &record.profile.to_string(),
    );
    let isolation_label = if record.kind == juggler_core::model::InstanceKind::Desktop {
        joins.desktop_labels.get(&provider).cloned()
    } else {
        None
    };
    let (model, model_source) = display_model(record.running.as_ref(), launch_model.as_ref());
    let terminal = is_terminal(record.status);
    let git = if terminal {
        None
    } else {
        crate::worktree::cached_status(&record.cwd)
    };
    let stats = joins.stats(record);
    let (identity_state, identity_label) = joins.identity(id);
    let (parked, parked_resets_at_ms) = joins.parked(id);
    let (lifecycle, lifecycle_at_ms) = joins.lifecycle(id);
    InstanceInfo {
        adopted: joins.adopted_ids.contains(&record.id),
        id: record.id.to_string(),
        launch_recipe_id: record.profile.to_string(),
        provider,
        account_id,
        account_label,
        model,
        launch_model,
        running_model: record
            .running
            .as_ref()
            .map(|observed| observed.model.clone()),
        model_source,
        status: record.status.as_str().to_string(),
        quota: quota_snapshot_of(&record.usage),
        tokens: tokens_info(record.usage.tokens),
        cpu_pct: stats.and_then(|s| s.cpu_pct),
        rss_bytes: stats.map(|s| s.rss_bytes),
        child_count: if terminal {
            Some(0)
        } else {
            stats.map(|s| s.child_count)
        },
        // AJ-E1520: `features::subagents::count::counted` fills it; null until read.
        subtask_count: None,
        git_branch: crate::worktree::branch_of(&record.cwd),
        // AJ-E1002: changed + untracked from the cached git status
        // (refreshed in the background, at most every 30 s; live Instances
        // only). Null = not read yet / not git — never 0.
        git_dirty_count: git.as_ref().map(|status| status.changed + status.untracked),
        git_ahead: git.as_ref().and_then(|status| status.ahead),
        git_behind: git.as_ref().and_then(|status| status.behind),
        git_worktree: Some(crate::worktree::is_linked_worktree(&record.cwd))
            .filter(|linked| *linked),
        needs_attention: needs_attention_of(
            record.status,
            record.attention.as_ref().map(|reason| reason.rule.as_str()),
        ),
        attention: record.attention.as_ref().map(|reason| AttentionInfo {
            rule: reason.rule.clone(),
            inputs: reason.inputs.clone(),
            since_ms: reason.since_ms,
        }),
        started_at_ms: record.started_at.millis(),
        last_activity_ms: record.last_activity.as_ref().map(|t| t.millis()),
        machine_id: record.machine.to_string(),
        cwd: record.cwd.to_string_lossy().into_owned(),
        kind: record.kind.as_str().to_string(),
        project_id: record.project.as_ref().map(ToString::to_string),
        conversation_id: record.conversation.as_ref().map(|c| c.as_str().to_string()),
        isolation_label,
        identity_state,
        identity_label,
        parked,
        parked_resets_at_ms,
        lifecycle,
        lifecycle_at_ms,
        label: label_of(&joins.marks, id),
        title: None,
        pinned: pinned_of(&joins.marks, id),
        runtime: None,
        // rc21: `features::launch::resume_gate::with_refusals` fills it.
        resume_refusal: None,
        app_id: joins.launched.remove(id),
        // D-159: `places::with_apps` files it (it reads the places).
        app: None,
        ending: ending_of(&joins.endings, record),
        continues: joins.continues(&record.id),
        went_on_in: joins.went_on.remove(id),
        // 0.5.11: `sessions::shown::stamp_sessions` says these, last.
        open: false,
        unlisted: None,
        need: None,
    }
}

/// AJ-E2311 item 1: each handed-over session of `records` whose
/// conversation went on in a later one of them on the same account (Open
/// in terminal and back, a resume after its limit): `its id → the latest
/// such one's`. A switch to another account isn't one (that original
/// stays a row of its own, "Stopped by a switch").
fn went_on_of(
    records: &[SessionRecord],
    recipe_index: &RecipeIndex,
) -> std::collections::HashMap<String, String> {
    let key = |record: &SessionRecord| {
        let account = recipe_index.get(record.profile.as_str())?.0.clone();
        Some((account, record.conversation.as_ref()?.as_str().to_owned()))
    };
    let mut latest: std::collections::HashMap<(String, String), &SessionRecord> =
        std::collections::HashMap::new();
    for record in records {
        if let Some(at) = key(record) {
            let kept = latest.entry(at).or_insert(record);
            if record.started_at > kept.started_at {
                *kept = record;
            }
        }
    }
    records
        .iter()
        .filter(|record| record.status == SessionStatus::HandedOver)
        .filter_map(|record| {
            let next = latest.get(&key(record)?)?;
            (next.id != record.id && next.started_at >= record.started_at)
                .then(|| (record.id.to_string(), next.id.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use juggler_core::model::{
        Account, AccountId, Confidence, InstanceKind, InstanceRecord, LaunchRecipe, ProfileId,
        QuotaWindow, SessionStatus, SettingsOverlay, Timestamp, TokenCounts, UsageSnapshot,
    };
    use juggler_core::storage::Storage;
    use juggler_supervisor::LiveProcessStats;

    use super::{LiveStatsMap, needs_attention_of, session_infos};
    use crate::features::sessions::dto::{
        InstanceInfo, NeedsAttention, QuotaSnapshotInfo, TokenCountsInfo,
    };

    /// A sacrificial git cwd: `<tmp>/.git/HEAD` with a branch ref. Never a
    /// real repository — fixtures only (workspace safety rule). Every call
    /// gets a unique directory: tests run in parallel and a shared path
    /// would let one test's `fs::write` truncate while another reads.
    fn git_cwd(branch: &str) -> std::path::PathBuf {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "aij-e401-{}-{}-{n}",
            std::process::id(),
            branch.replace('/', "-")
        ));
        let git = dir.join(".git");
        std::fs::create_dir_all(&git).expect("fixture .git dir");
        std::fs::write(git.join("HEAD"), format!("ref: refs/heads/{branch}\n"))
            .expect("fixture HEAD");
        dir
    }

    /// Every row, with no live stats, quota feeds or tasks.
    fn plain_rows(storage: &Storage) -> Vec<super::InstanceInfo> {
        session_infos(
            storage,
            &LiveStatsMap::new(),
            &std::collections::BTreeMap::new(),
            &[],
        )
        .expect("rows")
    }

    fn record(
        id: &str,
        recipe: &str,
        status: SessionStatus,
        cwd: std::path::PathBuf,
    ) -> InstanceRecord {
        crate::test_support::instance(id, recipe, status, cwd)
    }

    /// Storage seeded with one account, two launch recipes (with and
    /// without a model) and the four AJ-E401 fixture rows.
    fn fixture_storage() -> Storage {
        let storage = Storage::open_in_memory().expect("in-memory storage");
        storage
            .accounts()
            .insert(&Account {
                id: AccountId::new("acc-1"),
                harness: juggler_core::model::HarnessId::new("claude-code"),
                label: "Work Max".into(),
                plan: None,
                state_dir: std::env::temp_dir().join("aij-e401-account-state"),
                cleanup_opt_in: false,
                renewal_date: None,
                preview_opt_in: false,
                import_source_path: None,
                import_origin: None,
                imported_at: None,
                in_place: false,
            })
            .expect("seed account");
        for (id, model) in [("rec-1", Some("opus")), ("rec-2", None)] {
            storage
                .profiles()
                .insert(&LaunchRecipe {
                    id: ProfileId::new(id),
                    name: "fixture".into(),
                    account: AccountId::new("acc-1"),
                    settings_overlay: SettingsOverlay {
                        model: model.map(String::from),
                        env: Default::default(),
                        restart_on_crash: None,
                    },
                    default_cwd: None,
                })
                .expect("seed recipe");
        }

        // Full row: every source populated.
        let mut full = record(
            "sess-full",
            "rec-1",
            SessionStatus::Running,
            git_cwd("feat/read-model"),
        );
        full.usage = UsageSnapshot {
            tokens: TokenCounts {
                input: 12_345,
                output: 6_789,
                cache_read: 100,
                cache_write: 200,
                reasoning: 42,
            },
            window: Some(QuotaWindow {
                used_percentage: 42.5,
                resets_at: Some(Timestamp::from_millis(1_700_010_000_000)),
            }),
            confidence: Confidence::Computed,
            at_end: None,
        };
        storage.sessions().insert(&full).expect("seed full");

        // Quota-less row: no feed, tokens never observed.
        storage
            .sessions()
            .insert(&record(
                "sess-no-quota",
                "rec-1",
                SessionStatus::Running,
                std::env::temp_dir(),
            ))
            .expect("seed quota-less");

        // Model-less row, terminal: launch settings carry no model; a
        // finished Instance is not resource-measurable.
        storage
            .sessions()
            .insert(&record(
                "sess-no-model",
                "rec-2",
                SessionStatus::Finished,
                std::env::temp_dir(),
            ))
            .expect("seed model-less");

        // Dangling recipe rows cannot exist in storage (the sessions table
        // foreign-keys launch_recipe_id), so the join's generic-marker
        // fallback is covered by `unjoinable_rows_render_generic_markers`
        // below instead of an insert.

        // Waiting row with a resolvable account: attention reason present.
        storage
            .sessions()
            .insert(&record(
                "sess-waiting",
                "rec-1",
                SessionStatus::WaitingUser,
                std::env::temp_dir(),
            ))
            .expect("seed waiting");
        storage
    }

    #[allow(
        clippy::panic,
        reason = "fixture lookup: panicking names the missing row"
    )]
    fn row<'a>(rows: &'a [InstanceInfo], id: &str) -> &'a InstanceInfo {
        rows.iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("row {id} missing"))
    }

    /// AJ-E401 fixtures: full row, quota-less row, model-less row — absent
    /// data serialises as `null`, never `0`, `""`, or a guessed name.
    #[test]
    fn session_info_full_row_carries_every_field() {
        let storage = fixture_storage();
        let live: LiveStatsMap = [(
            "sess-full".to_string(),
            LiveProcessStats {
                child_count: 2,
                cpu_pct: Some(3.5),
                rss_bytes: 123_456,
            },
        )]
        .into_iter()
        .collect();
        let rows =
            session_infos(&storage, &live, &std::collections::BTreeMap::new(), &[]).expect("rows");
        let full = row(&rows, "sess-full");

        assert_eq!(full.account_id.as_deref(), Some("acc-1"));
        assert_eq!(full.account_label, "Work Max");
        assert_eq!(full.provider, "claude-code");
        assert_eq!(full.model.as_deref(), Some("opus"));
        let quota = full.quota.as_ref().expect("quota present");
        assert_eq!(
            quota,
            &QuotaSnapshotInfo {
                used_percentage: 42.5,
                resets_at_ms: Some(1_700_010_000_000),
                confidence: "computed".into(),
            }
        );
        assert_eq!(
            full.tokens,
            Some(TokenCountsInfo {
                input: 12_345,
                output: 6_789,
                cache_read: 100,
                cache_write: 200,
                reasoning: 42,
            })
        );
        assert_eq!(full.cpu_pct, Some(3.5));
        assert_eq!(full.rss_bytes, Some(123_456));
        assert_eq!(full.child_count, Some(2));
        assert_eq!(full.git_branch.as_deref(), Some("feat/read-model"));
        assert_eq!(full.needs_attention, None);
        assert_eq!(full.last_activity_ms, Some(1_700_000_060_000));
        assert_eq!(full.machine_id, "this-mac");
    }

    #[test]
    fn session_info_absent_data_is_null_not_zero() {
        let storage = fixture_storage();
        let rows = plain_rows(&storage);

        // Quota-less: no feed, no observed tokens, never sampled.
        let no_quota = row(&rows, "sess-no-quota");
        assert_eq!(no_quota.quota, None);
        assert_eq!(no_quota.tokens, None);
        assert_eq!(no_quota.cpu_pct, None);
        assert_eq!(no_quota.rss_bytes, None);
        assert_eq!(no_quota.child_count, None);
        // Non-git cwd: the field is omitted entirely, not blank.
        assert_eq!(no_quota.git_branch, None);

        // Model-less: null, never a guessed default model name.
        let no_model = row(&rows, "sess-no-model");
        assert_eq!(no_model.model, None);
        // Terminal status: nothing is live; child_count 0 is a fact, cpu
        // and rss are unmeasurable — null, not zero.
        assert_eq!(no_model.child_count, Some(0));
        assert_eq!(no_model.cpu_pct, None);
        assert_eq!(no_model.rss_bytes, None);
        assert_eq!(no_model.needs_attention, None);

        // Waiting: structured attention reason, not a re-derived guess.
        assert_eq!(
            row(&rows, "sess-waiting").needs_attention,
            Some(NeedsAttention::WaitingUser)
        );

        // Wire honesty: the serialised payload shows null, not zeroed
        // objects or empty strings.
        for id in ["sess-no-quota", "sess-no-model"] {
            let json = serde_json::to_string(row(&rows, id)).expect("serialize");
            assert!(json.contains(r#""quota":null"#), "{id}: {json}");
            assert!(json.contains(r#""tokens":null"#), "{id}: {json}");
            assert!(
                json.contains(r#""account_label":"Work Max""#),
                "{id}: {json}"
            );
        }
    }

    /// AJ-E413 Req.1: desktop rows carry the per-Provider isolation
    /// claim verbatim; terminal rows and unregistered providers stay
    /// `null` — the panel never guesses a limit.
    #[test]
    fn session_info_desktop_isolation_label_maps_per_provider() {
        let storage = fixture_storage();
        let mut desktop = record(
            "sess-desk",
            "rec-1",
            SessionStatus::Running,
            git_cwd("feat/x"),
        );
        desktop.kind = InstanceKind::Desktop;
        storage.sessions().insert(&desktop).expect("seed desktop");

        let labels = std::collections::BTreeMap::from([(
            "claude-code".to_string(),
            "Single-account app — Juggler tracks, cannot isolate".to_string(),
        )]);
        let rows = session_infos(&storage, &LiveStatsMap::new(), &labels, &[]).expect("rows");
        assert_eq!(
            row(&rows, "sess-desk").isolation_label.as_deref(),
            Some("Single-account app — Juggler tracks, cannot isolate")
        );
        // Terminal instances never carry a desktop claim.
        assert_eq!(row(&rows, "sess-full").isolation_label, None);
        // Desktop row whose provider has no registered label: null, not
        // an inherited or default claim.
        let bare = session_infos(
            &storage,
            &LiveStatsMap::new(),
            &std::collections::BTreeMap::new(),
            &[],
        )
        .expect("rows");
        assert_eq!(row(&bare, "sess-desk").isolation_label, None);
    }

    /// A storage seeded with `count` running sessions of one Account.
    fn bench_storage(count: u64) -> Storage {
        let storage = Storage::open_in_memory().expect("storage");
        storage
            .accounts()
            .insert(&Account {
                id: AccountId::new("acc-bench"),
                harness: juggler_core::model::HarnessId::new("claude-code"),
                label: "Bench".into(),
                plan: None,
                state_dir: std::env::temp_dir().join("aij-e401-bench"),
                cleanup_opt_in: false,
                renewal_date: None,
                preview_opt_in: false,
                import_source_path: None,
                import_origin: None,
                imported_at: None,
                in_place: false,
            })
            .expect("seed account");
        storage
            .profiles()
            .insert(&LaunchRecipe {
                id: ProfileId::new("rec-bench"),
                name: "bench".into(),
                account: AccountId::new("acc-bench"),
                settings_overlay: SettingsOverlay::default(),
                default_cwd: None,
            })
            .expect("seed recipe");
        for n in 0..count {
            let mut record = record(
                &format!("sess-bench-{n}"),
                "rec-bench",
                SessionStatus::Running,
                std::env::temp_dir(),
            );
            record.usage.tokens = TokenCounts {
                input: n,
                ..TokenCounts::default()
            };
            storage.sessions().insert(&record).expect("seed row");
        }
        storage
    }

    /// This thread's CPU time for one join over `storage`, in µs.
    fn join_micros(storage: &Storage, expected: usize) -> u128 {
        let start = cpu_time::ThreadTime::now();
        let rows = session_infos(
            storage,
            &LiveStatsMap::new(),
            &std::collections::BTreeMap::new(),
            &[],
        )
        .expect("rows");
        let spent = start.elapsed().as_micros();
        assert_eq!(rows.len(), expected);
        spent
    }

    /// AJ-E401 performance budget: the in-memory join (storage reads +
    /// per-row derivation, excluding the batched process-table refresh)
    /// grows with its rows, never with their square. Measured against a
    /// one-Instance join in the same run, interleaved, so a busy machine
    /// (or a VM's stolen time, which counts as this thread's) slows both
    /// alike: at load 16 the absolute 20 ms p95 failed for a join that
    /// takes well under 1 ms.
    #[test]
    fn session_info_join_scales_at_50_instances() {
        let one = bench_storage(1);
        let fifty = bench_storage(50);
        let mut base: Vec<u128> = Vec::new();
        let mut full: Vec<u128> = Vec::new();
        for _ in 0..101 {
            base.push(join_micros(&one, 1));
            full.push(join_micros(&fifty, 50));
        }
        base.sort_unstable();
        full.sort_unstable();
        let (base, full) = (base[50].max(1), full[50]);
        // Fixed reads dominate one Instance: 50 measured about 12 times one
        // (700 µs against 60 µs at load 17). The bar, twice that, sits near
        // 1.5 ms, well inside the old 20 ms budget: a full list read per
        // row measured 145 times (22 ms). One small read per row (14 times)
        // passes, as it passed the old budget.
        let ratio = full as f64 / base as f64;
        assert!(
            ratio < 24.0,
            "the 50-Instance join took {full}µs CPU against {base}µs for one ({ratio:.1}×): the join no longer scales with its rows"
        );
    }

    /// Unknown statuses cannot reach the read model: storage rejects them
    /// at row-mapping time (degrade-to-error, never a panic), so the wire
    /// only ever carries the nine vocabulary strings — verified by
    /// round-tripping every status through the mapper.
    #[test]
    fn session_info_status_vocabulary_is_the_nine_wire_strings() {
        let storage = fixture_storage();
        let rows = plain_rows(&storage);
        let vocabulary: Vec<&str> = rows.iter().map(|row| row.status.as_str()).collect();
        for wire in [
            "starting",
            "running",
            "waiting_user",
            "stuck",
            "quota_blocked",
            "finished",
            "stopped",
            "failed",
            "handed_over",
        ] {
            assert!(
                SessionStatus::parse(wire).is_some(),
                "wire status {wire} must parse"
            );
        }
        assert!(
            vocabulary
                .iter()
                .all(|status| SessionStatus::parse(status).is_some())
        );
        assert_eq!(
            needs_attention_of(SessionStatus::parse("quota_blocked").unwrap(), None),
            Some(NeedsAttention::QuotaBlocked)
        );
    }

    /// Defensive join fallback (storage FKs make this unreachable today):
    /// an unjoinable row renders generic `unknown` markers — account id
    /// `null`, provider/label never blank (AJ-E401 Req.2).
    #[test]
    fn unjoinable_rows_render_generic_markers() {
        use std::collections::BTreeMap;

        use super::resolved_join;
        let (account_id, account_label, provider, model) =
            resolved_join(&BTreeMap::new(), &BTreeMap::new(), "rec-gone");
        assert_eq!(account_id, None);
        assert_eq!(account_label, "unknown");
        assert_eq!(provider, "unknown");
        assert_eq!(model, None);
    }

    /// I-09 branch parsing: ref rows parse, detached and missing `.git`
    /// stay `None` (unknown, not a guess).
    #[test]
    fn git_branch_parses_refs_only() {
        let cwd = git_cwd("main");
        assert_eq!(crate::worktree::branch_of(&cwd), Some("main".to_string()));
        assert_eq!(crate::worktree::branch_of(&std::env::temp_dir()), None);
        let detached =
            std::env::temp_dir().join(format!("aij-e401-{}-detached", std::process::id()));
        std::fs::create_dir_all(detached.join(".git")).expect("fixture");
        std::fs::write(
            detached.join(".git/HEAD"),
            "0123456789abcdef0123456789abcdef01234567\n",
        )
        .expect("fixture");
        assert_eq!(crate::worktree::branch_of(&detached), None);
        std::fs::remove_dir_all(detached).ok();
        std::fs::remove_dir_all(cwd.join(".git")).ok();
    }

    /// AJ-E401 Req.5: the committed ts-rs output contains every new read
    /// model field (regenerated by `cargo test`; committed with the code).
    #[test]
    #[allow(clippy::panic, reason = "failure message names the missing file")]
    fn generated_ts_contains_read_model_fields() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/types/generated");
        // The export tests in this binary rewrite these files as it runs:
        // read one once it's whole (its type declared), not mid-write.
        let read = |name: &str| {
            for _ in 0..100 {
                let text = std::fs::read_to_string(format!("{dir}/{name}.ts"))
                    .unwrap_or_else(|error| panic!("generated {name}.ts: {error}"));
                if text.contains(&format!("export type {name} ")) && text.trim_end().ends_with(';')
                {
                    return text;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("generated {name}.ts never read whole");
        };
        let instance = read("InstanceInfo");
        for field in [
            "account_id",
            "account_label",
            "model",
            "quota",
            "tokens",
            "cpu_pct",
            "rss_bytes",
            "child_count",
            "subtask_count",
            "git_branch",
            "git_dirty_count",
            "needs_attention",
            "last_activity_ms",
            "machine_id",
        ] {
            assert!(
                instance.contains(&format!("{field}:")),
                "InstanceInfo.ts is missing `{field}`"
            );
        }
        for (name, fields) in [
            (
                "QuotaSnapshotInfo",
                &["used_percentage", "resets_at_ms", "confidence"][..],
            ),
            (
                "TokenCountsInfo",
                &["input", "output", "cache_read", "cache_write", "reasoning"][..],
            ),
            (
                "InstanceResourcesInfo",
                &["id", "cpu_pct", "rss_bytes", "child_count"][..],
            ),
            ("InstanceQuotaInfo", &["id", "quota"][..]),
        ] {
            let file = read(name);
            for field in fields {
                assert!(
                    file.contains(&format!("{field}:")),
                    "{name}.ts is missing `{field}`"
                );
            }
        }
        let needs = read("NeedsAttention");
        for variant in [
            "waiting_user",
            "stuck",
            "quota_blocked",
            "limit_reset",
            "failed",
        ] {
            assert!(
                needs.contains(variant),
                "NeedsAttention.ts is missing `{variant}`"
            );
        }
    }

    /// AJ-E805 (0.4.5): the readers of the live stats (the 5 s emission,
    /// the heuristics, every list the window asks for) read what the 2 s
    /// tick sampled; each ran a whole sampling tick of its own (the
    /// process table read again, the zombies' `ps`, the reconcile).
    #[test]
    fn a_reader_takes_the_ticks_stats_without_sampling_again() {
        let dir = tempfile::tempdir().expect("temp dir");
        let state = crate::test_support::bare_state(dir.path().join("data"));
        let ticks = || state.resources.lock().expect("collector").work().ticks;
        // No tick ran yet: the first reader samples.
        let _ = super::live_stats_of(&state);
        assert_eq!(ticks(), 1);
        for _ in 0..5 {
            let _ = super::live_stats_of(&state);
        }
        assert_eq!(ticks(), 1, "fresh stats are read, never sampled again");
    }
}
