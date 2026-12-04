//! ADR-0040 §6.3 to §6.6 (AJ-E3836, step 16): **Bot's background jobs.**
//! A job is a `background` run started only by the user ([`start`]): its
//! goal is the user's question, never model text. It runs in slices on
//! the one scheduler (ADR-0039): handler [`HANDLER`], payload `{job_id}`
//! only, an `At` schedule made by the app and not in the user's list. A
//! slice runs steps until 8 model steps or 60 s of work
//! ([`super::agent::SLICE`]), each step one broker request in lane 4 with
//! a 90 s ticket, each step kept as it ends; then it re-arms the job's
//! schedule and returns. A step still waiting at its deadline (lane 4
//! paused while the Mac is busy) pauses the job: one `wait` step, and the
//! next slice in two minutes.
//!
//! **Resume** (§6.4): a slice rebuilds everything a step reads from the
//! job's row and its steps, so the scheduler's missed-run rule after a
//! restart is all resuming takes. It goes on only while the pinned model
//! is still the one Bot runs on and the job is under 24 hours old;
//! otherwise it ends with one plain sentence posted to its topic.
//!
//! **The result** (§6.6) is a turn in the job's own topic, with its
//! citations and "Checked against N records"; the notification is calm:
//! a bell entry and, when AI Juggler isn't in front, one system
//! notification, under the switch of the things the user asked to be
//! told about (a watch's, as reminders ride it). **Stop** is by id
//! ([`stop`]).

use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_core::storage::memory::bot_jobs::{BotJobProgress, BotJobRow, NewBotJob};
use juggler_core::storage::memory::{Actor, NewEvent, NewTurn, Stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::agent::budget::{Budget, RunKind, Used};
use super::agent::{
    Carried, GOAL_MAX, Goal, Note, Outcome, RunCx, RunEnd, RunSink, SLICE, StepRecord, run_from,
};
use super::dto::BotOutcome;
use super::history::{Meta, cites_json, shown_text};
use super::model::BotModel;
use crate::error::{AppError, AppResult};
use crate::features::ai::broker::Lane;
use crate::features::ai::engine::{Request, Stop};
use crate::features::ai::run::{AiEngineStatusInfo, AiFailure, Generated};
use crate::features::ai::tools::{Issued, RefKind, RefTable, Row};
use crate::features::schedule::registry::{
    Outcome as RunOutcome, Priority, RunCtx, ScheduleHandler,
};
use crate::state::AppState;

/// The handler's id.
pub const HANDLER: &str = "bot_job";
/// The module that owns the jobs' schedules.
pub const OWNER: &str = "bot";
/// A job older than this ends rather than resumes (§6.4).
pub const RESUME_WITHIN_MS: i64 = 24 * 60 * 60 * 1000;
/// The rest before the next slice.
pub(super) const NEXT_SLICE_MS: i64 = 1_000;
/// A paused job's next look (§6.3).
const PAUSE_REST_MS: i64 = 2 * 60 * 1000;
/// Each step's ticket (§6.3).
const STEP_DEADLINE: Duration = Duration::from_secs(90);
/// A slice ends within the handler's timeout (120 s).
pub(super) const SLICE_WALL: Duration = Duration::from_secs(110);

/// The schedule's data: the job, by id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobPayload {
    /// The job's id.
    pub job_id: String,
}

/// The `bot_job` handler.
pub struct BotJob;

impl ScheduleHandler for BotJob {
    fn id(&self) -> &'static str {
        HANDLER
    }
    fn owner(&self) -> &'static str {
        OWNER
    }
    fn timeout(&self) -> Duration {
        Duration::from_secs(120)
    }
    fn priority(&self) -> Priority {
        Priority::App
    }
    fn validate(&self, payload: &Value) -> Result<(), &'static str> {
        let data: JobPayload = serde_json::from_value(payload.clone()).map_err(|_| "payload")?;
        if juggler_core::storage::memory::code_like(&data.job_id, 64) {
            Ok(())
        } else {
            Err("job_id")
        }
    }
    fn run(&self, payload: &Value, ctx: &RunCtx<'_>) -> RunOutcome {
        let Ok(data) = serde_json::from_value::<JobPayload>(payload.clone()) else {
            return RunOutcome::Failed {
                retry: false,
                code: "payload",
            };
        };
        let live = super::model::Live::new(crate::features::ai::service::shared(), ctx.state);
        match slice(ctx.state, &data.job_id, &live, ctx.now_ms) {
            Ok(()) => RunOutcome::Done,
            Err(error) => {
                tracing::warn!(?error, "bot job: a slice failed");
                RunOutcome::Failed {
                    retry: false,
                    code: "slice",
                }
            }
        }
    }
}

/// A run's progress for the window (`AppEvent::BotRunChanged`, §6.5).
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotRunChanged {
    /// The run.
    pub run_id: String,
    /// Its topic.
    pub conversation_id: String,
    /// `queued`, `running`, `paused`, `done`, `failed`, `stopped`,
    /// `interrupted`.
    pub state: String,
    /// The step that just ended, as the step list words it (its key and
    /// arguments, never model text).
    pub step: Option<BotStepLineInfo>,
}

/// One step's line for the window (§10): code-written, never model text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotStepLineInfo {
    /// Its place in the run.
    pub seq: u32,
    /// `model`, `tool`, `sub`, `note`, `answer`, `wait`, `stop`.
    pub kind: String,
    /// The words' key (`thinking`, `searched`, `paused`, …).
    pub key: String,
    /// The words' arguments.
    pub args: Vec<String>,
    /// Records it returned.
    pub count: Option<u32>,
    /// How long it took, in milliseconds.
    pub ms: u32,
}

/// Tells the window a run changed: at most four times a second per run
/// (a burst folded into its last), and nothing while no window listens.
pub(super) fn tell(changed: &BotRunChanged) {
    use std::collections::HashMap;
    use std::sync::Mutex;
    static LAST: std::sync::OnceLock<Mutex<HashMap<String, Instant>>> = std::sync::OnceLock::new();
    let last = LAST.get_or_init(Mutex::default);
    let ended = !matches!(changed.state.as_str(), "queued" | "running" | "paused");
    if let Ok(mut last) = last.lock() {
        let now = Instant::now();
        if !ended
            && last
                .get(&changed.run_id)
                .is_some_and(|at| now.duration_since(*at) < Duration::from_millis(250))
        {
            return;
        }
        if ended {
            last.remove(&changed.run_id);
        } else {
            last.insert(changed.run_id.clone(), now);
        }
    }
    super::commands::run_changed(changed);
}

/// Each step kept as it ends, and told.
pub(super) struct JobSink<'a> {
    pub(super) state: &'a Arc<AppState>,
    pub(super) job: &'a BotJobRow,
}

impl RunSink for JobSink<'_> {
    fn step(&mut self, step: &StepRecord) {
        let now = self.state.notifier.clock().now;
        if let Ok(storage) = self.state.storage.lock()
            && let Err(error) =
                storage
                    .bot_jobs()
                    .append_step(&super::jobs::step_row(&self.job.id, step, now))
        {
            tracing::warn!(?error, "bot job: a step wasn't kept");
        }
        tell(&BotRunChanged {
            run_id: self.job.id.clone(),
            conversation_id: self.job.conversation_id.clone(),
            state: "running".to_owned(),
            step: Some(step_line(step)),
        });
    }
}

/// A step's line for the window, as the step list words it.
pub(super) fn step_line(step: &super::agent::StepRecord) -> BotStepLineInfo {
    BotStepLineInfo {
        seq: step.seq,
        kind: step
            .kind
            .map_or("stop", super::agent::StepKind::word)
            .to_owned(),
        key: step.line.key.to_owned(),
        args: step.line.args.clone(),
        count: step.count,
        ms: u32::try_from(step.ms).unwrap_or(u32::MAX),
    }
}

/// Each step's ticket ends at [`STEP_DEADLINE`] (or the slice's own end),
/// still stopped with the job.
pub(super) struct StepDeadline<'a> {
    pub(super) inner: &'a dyn BotModel,
    pub(super) slice_ends: Instant,
}

impl BotModel for StepDeadline<'_> {
    fn status(&self) -> AiEngineStatusInfo {
        self.inner.status()
    }

    fn generate(&self, request: &Request, stop: &Stop) -> Result<Generated, AiFailure> {
        self.generate_in(request, stop, Some(Lane::Background))
    }

    fn generate_in(
        &self,
        request: &Request,
        stop: &Stop,
        lane: Option<Lane>,
    ) -> Result<Generated, AiFailure> {
        let deadline = (Instant::now() + STEP_DEADLINE).min(self.slice_ends);
        self.inner.generate_in(request, &stop.until(deadline), lane)
    }

    fn tool_protocol(&self) -> crate::features::ai::engine::ToolProtocol {
        self.inner.tool_protocol()
    }

    fn runs_steps(&self) -> bool {
        self.inner.runs_steps()
    }
}

/// The model id Bot runs on now (`None`: no AI for Bot).
fn routed_model(state: &AppState) -> Option<String> {
    crate::features::ai::service::route_on(
        crate::features::ai::service::shared(),
        state,
        crate::features::ai::dto::AiJob::Bot.job(),
    )
    .ok()
    .map(|routed| routed.card.model)
}

/// Starts a background job for the turn `turn_id` (the user's Start on
/// its confirm card): the turn's question is the goal, its chips the
/// refs, Bot's model now the pinned one. The job's id.
///
/// # Errors
///
/// No such turn; no AI for Bot; the scheduler not running; storage.
pub fn start(state: &Arc<AppState>, turn_id: &str) -> AppResult<String> {
    start_on(state, turn_id, routed_model(state))
}

/// [`start`] with the pinned model given (a test's).
///
/// # Errors
///
/// As [`start`].
pub fn start_on(state: &Arc<AppState>, turn_id: &str, model: Option<String>) -> AppResult<String> {
    let model = model.ok_or_else(|| AppError::Validation {
        subject: "bot job",
        message: "no AI for Bot".to_owned(),
    })?;
    let now = state.notifier.clock().now;
    let id = super::jobs::fresh_id(now);
    {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        let turn = storage
            .chat()
            .turn(turn_id)
            .map_err(super::commands::memory_error)?
            .ok_or_else(|| AppError::Validation {
                subject: "bot job",
                message: "no such turn".to_owned(),
            })?;
        let meta: Meta = serde_json::from_str(&turn.entities).unwrap_or_default();
        let chips: Vec<Issued> = meta.refs.iter().map(super::dto::BotRef::issued).collect();
        let goal: String = turn.question.chars().take(GOAL_MAX).collect();
        storage
            .bot_jobs()
            .insert(&NewBotJob {
                id: &id,
                kind: RunKind::Background.word(),
                parent_id: None,
                conversation_id: &turn.topic,
                // The turn it answers until its result is posted (then
                // that turn's): the window shows the job under it.
                turn_id: Some(turn_id),
                state: "queued",
                goal: &goal,
                refs: &serde_json::to_string(&chips).unwrap_or_else(|_| "[]".to_owned()),
                model: Some(&model),
                budget: &serde_json::to_string(&Budget::of(RunKind::Background))
                    .unwrap_or_else(|_| "{}".to_owned()),
                now_ms: now,
            })
            .map_err(AppError::from)?;
    }
    arm(state, &id, now)?;
    Ok(id)
}

/// The job's next slice at `at_ms`: a fresh `At` schedule, its id kept on
/// the job (the one before it ended when it fired).
pub(super) fn arm(state: &Arc<AppState>, job_id: &str, at_ms: i64) -> AppResult<()> {
    use crate::features::schedule::store::{CreatedBy, NewSchedule, create};
    use crate::features::schedule::trigger::{MissedPolicy, Modifiers, Spec, Trigger};
    let registry = state
        .schedules
        .registry()
        .cloned()
        .ok_or_else(|| AppError::Validation {
            subject: "bot job",
            message: "the scheduler isn't running".to_owned(),
        })?;
    let now = state.notifier.clock().now;
    {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        let ctx = crate::features::schedule::service::context(&storage);
        let made = create(
            &storage,
            &registry,
            NewSchedule {
                owner: OWNER,
                handler: HANDLER,
                payload: serde_json::json!({ "job_id": job_id }),
                spec: Spec {
                    trigger: Trigger::At {
                        at_ms: at_ms.max(now),
                    },
                    modifiers: Modifiers::once(),
                    missed: MissedPolicy::RunOnce,
                },
                user_visible: false,
                created_by: CreatedBy::App,
                title: "Bot's background job".to_owned(),
            },
            &ctx,
            now,
        )
        .map_err(|error| AppError::Validation {
            subject: "bot job",
            message: error.to_string(),
        })?;
        storage
            .bot_jobs()
            .set_schedule(job_id, &made.row.id)
            .map_err(AppError::from)?;
    }
    state.schedules.changed();
    Ok(())
}

/// The kept handle table (`issued`): handle, kind and id.
#[derive(Deserialize)]
struct IssuedKept {
    kind: RefKind,
    id: String,
}

/// A kept ref kind as a result row's kind.
const fn row_kind(kind: RefKind) -> Option<super::dto::BotRowKind> {
    use super::dto::BotRowKind;
    Some(match kind {
        RefKind::Session => BotRowKind::Session,
        RefKind::Task => BotRowKind::Task,
        RefKind::Account => BotRowKind::Account,
        RefKind::Memory => BotRowKind::Memory,
        RefKind::FeedItem => BotRowKind::FeedItem,
        RefKind::Pool => BotRowKind::Pool,
        RefKind::Project | RefKind::App => return None,
    })
}

/// A step outcome that counted as an error.
fn erred(outcome: &str) -> bool {
    !matches!(
        outcome,
        "ok" | "calls" | "answer" | "repeated" | "paused" | "stopped" | "answered"
    )
}

/// Everything a step reads, rebuilt from the job's row and its steps
/// (§6.4): the chips, every row issued (read again by id, how each stands
/// now; a gone one keeps its place), the scratchpad, the results'
/// summaries, the ledger, the calls that ran and what was used.
fn carried(
    state: &Arc<AppState>,
    job: &BotJobRow,
    world: &super::world::World,
) -> AppResult<Carried> {
    let chips: Vec<Issued> = serde_json::from_str(&job.refs).unwrap_or_default();
    let mut refs = RefTable::with_chips(chips);
    let issued: Vec<IssuedKept> = serde_json::from_str(&job.issued).unwrap_or_default();
    for kept in &issued {
        let Some(kind) = row_kind(kept.kind) else {
            continue;
        };
        let row: Row = world.find(kind, &kept.id).cloned().unwrap_or_else(|| Row {
            gone: true,
            ..super::world::empty_row(kind, kept.id.clone(), String::new())
        });
        refs.issue(&row);
    }
    let notes: Vec<Note> = serde_json::from_str(&job.scratchpad).unwrap_or_default();
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let mut steps = Vec::new();
    loop {
        let after = steps.last().map_or(
            0,
            |s: &juggler_core::storage::memory::bot_jobs::BotStepRow| s.seq,
        );
        let page = storage
            .bot_jobs()
            .steps(
                &job.id,
                after,
                juggler_core::storage::memory::bot_jobs::STEPS_PAGE,
            )
            .map_err(AppError::from)?;
        let full = page.len()
            >= usize::try_from(juggler_core::storage::memory::bot_jobs::STEPS_PAGE)
                .unwrap_or(usize::MAX);
        steps.extend(page);
        if !full {
            break;
        }
    }
    drop(storage);
    let mut out = Carried {
        refs,
        notes,
        used: Used {
            steps: u32::try_from(job.used_steps).unwrap_or(0),
            tools: u32::try_from(job.used_tools).unwrap_or(0),
            tokens: u32::try_from(job.used_tokens).unwrap_or(0),
            ms: u64::try_from(job.used_ms).unwrap_or(0),
            subs: 0,
            errors: 0,
        },
        done: u32::try_from(steps.len()).unwrap_or(u32::MAX),
        waiting: steps.last().is_some_and(|s| s.kind == "wait"),
        ..Carried::default()
    };
    for step in &steps {
        let handles: Vec<String> = serde_json::from_str(&step.refs).unwrap_or_default();
        if step.kind == "sub" {
            out.used.subs = out.used.subs.saturating_add(1);
        }
        if erred(&step.outcome) && step.kind != "model" && step.kind != "wait" {
            out.used.errors = out.used.errors.saturating_add(1);
        }
        let Some(tool) = step.tool.as_deref() else {
            continue;
        };
        if step.kind == "tool" || step.kind == "sub" {
            out.ledger.push(super::agent::prompt::ledger_line(
                u32::try_from(step.seq).unwrap_or(0),
                tool,
                &crate::features::ai::tools::StepLine::default(),
                &step.outcome,
                &handles,
            ));
        }
        if let Some(summary) = step.summary.as_deref().filter(|s| !s.is_empty()) {
            out.earlier.push(summary.to_owned());
            if step.outcome == "ok" {
                out.seen.push((
                    tool.to_owned(),
                    step.args.clone().unwrap_or_default(),
                    1,
                    summary.to_owned(),
                ));
            }
        }
    }
    Ok(out)
}

/// Why a job ended without its result, and the one sentence its topic
/// gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ended {
    TooLong,
    ModelChanged,
    NoModel,
}

impl Ended {
    const fn code(self) -> &'static str {
        match self {
            Self::TooLong => "interrupted:too_long_paused",
            Self::ModelChanged => "interrupted:model_changed",
            Self::NoModel => "interrupted:no_model",
        }
    }

    const fn why(self) -> &'static str {
        match self {
            Self::TooLong => "it waited more than a day",
            Self::ModelChanged => "the AI model changed",
            Self::NoModel => "Bot has no AI model now",
        }
    }
}

/// One slice of the job `job_id` on `model` (the handler's run).
///
/// # Errors
///
/// Storage; the scheduler not running when it re-arms.
pub fn slice(state: &Arc<AppState>, job_id: &str, model: &dyn BotModel, now: i64) -> AppResult<()> {
    let job = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        storage.bot_jobs().get(job_id).map_err(AppError::from)?
    };
    let Some(job) = job.filter(|j| j.ended_ms.is_none() && j.kind == "background") else {
        return Ok(());
    };
    if now.saturating_sub(job.created_ms) > RESUME_WITHIN_MS {
        return interrupted(state, &job, Ended::TooLong, now);
    }
    match routed_model(state).or_else(|| model.status().model_id) {
        None => return interrupted(state, &job, Ended::NoModel, now),
        Some(routed) if job.model.as_deref().is_some_and(|pinned| pinned != routed) => {
            return interrupted(state, &job, Ended::ModelChanged, now);
        }
        Some(_) => {}
    }
    let world = super::world::gather(state)?;
    let carried = carried(state, &job, &world)?;
    let goal = Goal {
        question: job.goal.clone(),
        lang: super::question::read(&job.goal).lang,
        chips: carried.refs.chips().to_vec(),
        conversation: Vec::new(),
    };
    {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        let _ = storage.bot_jobs().set_state(&job.id, "running", now);
    }
    tell(&BotRunChanged {
        run_id: job.id.clone(),
        conversation_id: job.conversation_id.clone(),
        state: "running".to_owned(),
        step: None,
    });
    // A code-planned model's job runs as planned slices (code's reads, the
    // model writing at the end), never the free loop it can't drive.
    if super::planned::on(model) {
        return super::planned_job::slice(state, &job, model, &world, carried);
    }
    let asking = super::running::shared().begin(Some(&job.id));
    let slice_ends = Instant::now() + SLICE_WALL;
    let stop = asking.stop().until(slice_ends);
    let stepped = StepDeadline {
        inner: model,
        slice_ends,
    };
    let reads = super::tools::app_reads::AppReads::new(state, now);
    let registry = crate::features::ai::tools::registry::shared();
    let words = vec![job.goal.clone()];
    let status = model.status();
    let cx = RunCx {
        reads: &reads,
        registry: &registry,
        kind: RunKind::Background,
        lane: Some(Lane::Background),
        on_device: crate::features::ai::models::Engine::named_on_this_computer(
            status.engine.as_deref(),
        ),
        last_messages: crate::features::conversations::last_messages::enabled(state),
        now_ms: now,
        stop: &stop,
        user_words: &words,
        drafts: false,
        budget: None,
    };
    let mut sink = JobSink { state, job: &job };
    let end = run_from(&cx, &goal, &stepped, &mut sink, carried, Some(SLICE));
    drop(asking);
    // Stopped by id: `stop` already ended it and told its topic.
    if end.outcome == Outcome::Stopped {
        return Ok(());
    }
    let now = state.notifier.clock().now;
    let live = match end.outcome {
        Outcome::Sliced => Some(("running", NEXT_SLICE_MS)),
        Outcome::Paused => Some(("paused", PAUSE_REST_MS)),
        _ => None,
    };
    keep_progress(state, &job, &end, live.map_or("running", |(s, _)| s), now)?;
    match (live, &end.outcome) {
        (Some((run_state, rest)), _) => {
            tell(&BotRunChanged {
                run_id: job.id.clone(),
                conversation_id: job.conversation_id.clone(),
                state: run_state.to_owned(),
                step: None,
            });
            arm(state, &job.id, now.saturating_add(rest))
        }
        (None, Outcome::NoRow) => interrupted(state, &job, Ended::NoModel, now),
        (None, _) => finish(state, &job, &end, &status, now),
    }
}

/// The run's progress kept: its handles (ids only), its scratchpad (at
/// most 8 KB, the oldest notes dropped first) and what it used.
pub(super) fn keep_progress(
    state: &Arc<AppState>,
    job: &BotJobRow,
    end: &RunEnd,
    run_state: &str,
    now: i64,
) -> AppResult<()> {
    #[derive(Serialize)]
    struct Kept<'a> {
        handle: String,
        kind: RefKind,
        id: &'a str,
    }
    let issued: Vec<Kept<'_>> = end
        .refs
        .rows()
        .enumerate()
        .map(|(i, row)| Kept {
            handle: format!("r{}", i + 1),
            kind: RefKind::of_row(row.kind),
            id: row.id.as_str(),
        })
        .collect();
    let mut notes: &[Note] = &end.notes;
    let mut scratchpad = serde_json::to_string(notes).unwrap_or_else(|_| "[]".to_owned());
    while scratchpad.len() > 8192 && !notes.is_empty() {
        notes = &notes[1..];
        scratchpad = serde_json::to_string(notes).unwrap_or_else(|_| "[]".to_owned());
    }
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    storage
        .bot_jobs()
        .progress(
            &job.id,
            &BotJobProgress {
                state: run_state,
                issued: &serde_json::to_string(&issued).unwrap_or_else(|_| "[]".to_owned()),
                scratchpad: &scratchpad,
                used_steps: i64::from(end.used.steps),
                used_tools: i64::from(end.used.tools),
                used_tokens: i64::from(end.used.tokens),
                used_ms: i64::try_from(end.used.ms).unwrap_or(i64::MAX),
                records_checked: i64::from(end.records_checked),
                has_agent_words: job.has_agent_words || end.steps.iter().any(|s| s.untrusted),
                now_ms: now,
            },
        )
        .map_err(AppError::from)?;
    Ok(())
}

/// Posts a turn into the job's topic, links it to the job and ends the
/// job; told to the window.
#[expect(
    clippy::too_many_arguments,
    reason = "one post's parts, written together"
)]
pub(super) fn post(
    state: &Arc<AppState>,
    job: &BotJobRow,
    outcome: BotOutcome,
    shown: Option<&str>,
    rows: &[Row],
    meta: &Meta,
    ended: (&str, &str, Option<&str>),
    now: i64,
) -> AppResult<String> {
    let (run_state, code, result) = ended;
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let kept = storage
        .chat()
        .append_in(
            &job.conversation_id,
            &NewTurn {
                at_ms: now,
                question: &job.goal,
                outcome: outcome.code(),
                shown,
                cites: &cites_json(rows),
                entities: &serde_json::to_string(meta).unwrap_or_else(|_| "{}".to_owned()),
                has_agent_words: job.has_agent_words || rows.iter().any(|r| r.quote.is_some()),
            },
        )
        .map_err(super::commands::memory_error)?;
    let repo = storage.bot_jobs();
    repo.set_turn(&job.id, &kept.id).map_err(AppError::from)?;
    repo.end(&job.id, run_state, code, result, now)
        .map_err(AppError::from)?;
    let _ = repo.prune_background(juggler_core::storage::memory::bot_jobs::BACKGROUND_KEPT);
    let mut event = NewEvent::new(now, Stream::Chat, "turn", Actor::App);
    event.subject = Some(("chat_turn", kept.id.clone()));
    event.payload =
        serde_json::json!({ "outcome": outcome.code(), "run": code, "rows": rows.len() });
    let _ = storage.ai_log().append(&event, None);
    drop(storage);
    tell(&BotRunChanged {
        run_id: job.id.clone(),
        conversation_id: job.conversation_id.clone(),
        state: run_state.to_owned(),
        step: None,
    });
    Ok(kept.id)
}

/// The job's result, posted as its own turn (§6.6), and the calm
/// notification.
fn finish(
    state: &Arc<AppState>,
    job: &BotJobRow,
    end: &RunEnd,
    status: &AiEngineStatusInfo,
    now: i64,
) -> AppResult<()> {
    let model_name = end
        .model_name
        .clone()
        .or_else(|| status.model_name.clone())
        .unwrap_or_default();
    let shown = super::run_turn::shown(end, model_name);
    let chips: Vec<Issued> = serde_json::from_str(&job.refs).unwrap_or_default();
    let mut meta = Meta {
        refs: chips
            .iter()
            .map(|c| super::dto::BotRef {
                kind: c.kind,
                id: c.id.clone(),
                name: c.name.clone(),
                at: 0,
            })
            .collect(),
        lang: super::question::read(&job.goal).lang,
        looked: Some(super::dto::BotLooked {
            reach: "run".to_owned(),
            scope: None,
            memories: 0,
            run: Some(job.id.clone()),
            steps: None,
            records: Some(end.records_checked),
            counted: None,
        }),
        total: end.records_checked,
        unknown: shown.unknown,
        failure: shown.failure,
        ..Meta::default()
    };
    if let Some(written) = &shown.written {
        meta.written_model = Some(written.model_name.clone());
        meta.written_cites = written.parts.iter().map(|p| p.cites.clone()).collect();
    }
    if let Some(general) = &shown.general {
        meta.general_model = Some(general.model_name.clone());
    }
    let text = shown_text(shown.written.as_ref())
        .or_else(|| shown.general.as_ref().map(|g| g.text.clone()));
    let (run_state, code) = match &end.outcome {
        Outcome::Failed(_) => ("failed", "failed"),
        Outcome::Answered(_) => ("done", "answered"),
        _ => ("done", end.outcome.code()),
    };
    post(
        state,
        job,
        shown.outcome,
        text.as_deref(),
        &shown.rows,
        &meta,
        (run_state, code, None),
        now,
    )?;
    notify(state, job, run_state == "done");
    Ok(())
}

/// A job that can't go on (§6.4): one plain sentence in its topic, and
/// the same calm notification.
fn interrupted(state: &Arc<AppState>, job: &BotJobRow, why: Ended, now: i64) -> AppResult<()> {
    let sentence = format!(
        "Your background job \u{201c}{}\u{201d} couldn't go on: {}.",
        super::question::after_post(&job.goal)
            .chars()
            .take(80)
            .collect::<String>(),
        why.why()
    );
    let meta = Meta {
        lang: super::question::read(&job.goal).lang,
        unknown: Some(super::dto::BotUnknown::Unverified),
        ..Meta::default()
    };
    post(
        state,
        job,
        BotOutcome::DontKnow,
        Some(&sentence),
        &[],
        &meta,
        ("interrupted", why.code(), None),
        now,
    )?;
    notify(state, job, false);
    Ok(())
}

/// The calm notification (§6.6): a bell entry, and a system notification
/// only when AI Juggler isn't in front (the batch's own rule), never a
/// sound; under the switch of what the user asked to be told about.
pub(super) fn notify(state: &Arc<AppState>, job: &BotJobRow, finished: bool) {
    use crate::features::notifications::batch::Item;
    use crate::features::notifications::centre;
    use crate::features::notifications::engine::{Kind, Target};
    use juggler_core::storage::NewNotice;
    let what: String = job.goal.chars().take(60).collect();
    let title = if finished {
        format!("Bot finished \u{201c}{what}\u{201d}")
    } else {
        format!("Bot's job \u{201c}{what}\u{201d} stopped")
    };
    let key = format!("bot-job:{}", job.id);
    let notice = NewNotice {
        key: key.clone(),
        kind: crate::features::notifications::watch_alerts::KIND.to_owned(),
        title: title.clone(),
        detail: "Your background job".to_owned(),
        ..NewNotice::default()
    };
    let now = crate::commands::now_millis();
    let told = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| centre::record(&storage, &notice, now).ok().flatten());
    if told.is_none() {
        return;
    }
    crate::features::notifications::changed(state);
    crate::features::notifications::hand_over(
        state,
        vec![Item {
            name: title.clone(),
            phrase: "background job".to_owned(),
            phrase_many: "background jobs".to_owned(),
            title,
            body: "Your background job".to_owned(),
            watch: true,
            ..Item::new(key, Kind::Watch, Target::Centre, 1)
        }],
    );
}

/// Stops the job `job_id` (§6.4): its running generation cancelled, its
/// schedule removed, the topic told "Stopped" with the records it had
/// read. Whether it was live.
///
/// # Errors
///
/// Storage.
pub fn stop(state: &Arc<AppState>, job_id: &str) -> AppResult<bool> {
    let job = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        storage.bot_jobs().get(job_id).map_err(AppError::from)?
    };
    let Some(job) = job.filter(|j| j.ended_ms.is_none() && j.kind == "background") else {
        return Ok(false);
    };
    let _ = super::running::shared().stop(job_id);
    if let Some(schedule) = &job.schedule_id
        && let Ok(storage) = state.storage.lock()
    {
        let _ = storage.schedules().remove(schedule);
    }
    state.schedules.changed();
    let world = super::world::gather(state)?;
    let rows: Vec<Row> = carried(state, &job, &world)?
        .refs
        .rows()
        .filter(|r| !r.gone)
        .take(8)
        .cloned()
        .collect();
    let meta = Meta {
        lang: super::question::read(&job.goal).lang,
        total: u32::try_from(job.records_checked).unwrap_or(0),
        ..Meta::default()
    };
    let now = state.notifier.clock().now;
    post(
        state,
        &job,
        BotOutcome::Stopped,
        None,
        &rows,
        &meta,
        ("stopped", "stopped", None),
        now,
    )?;
    Ok(true)
}

/// A run's steps for the window, a page at a time (`bot_run_steps`,
/// §6.5): each step's line as kept (its kind, the tool it called, its
/// count and time), never model text.
///
/// # Errors
///
/// A cursor this app didn't make; storage.
pub fn steps(
    state: &Arc<AppState>,
    run_id: &str,
    request: &crate::paging::PageRequest,
) -> AppResult<crate::paging::Page<BotStepLineInfo>> {
    use crate::paging::{SortKey, page_of_fetched};
    let after = request
        .start_after()?
        .and_then(|key| key.ranks.first().copied())
        .unwrap_or(0);
    let limit = request.limit().min(
        usize::try_from(juggler_core::storage::memory::bot_jobs::STEPS_PAGE).unwrap_or(100) - 1,
    );
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let rows = storage
        .bot_jobs()
        .steps(run_id, after, u32::try_from(limit + 1).unwrap_or(u32::MAX))
        .map_err(AppError::from)?;
    let fetched = rows
        .into_iter()
        .map(|row| {
            let key = match row.kind.as_str() {
                "model" => "thinking",
                "note" => "noted",
                "answer" => "answered",
                "wait" => "paused",
                "sub" => "asked_helper",
                "tool" => "tool",
                _ => "stopped",
            };
            (
                SortKey::new([row.seq], run_id),
                BotStepLineInfo {
                    seq: u32::try_from(row.seq).unwrap_or(0),
                    kind: row.kind.clone(),
                    key: key.to_owned(),
                    args: row.tool.into_iter().collect(),
                    count: row.count.and_then(|n| u32::try_from(n).ok()),
                    ms: u32::try_from(row.ms).unwrap_or(u32::MAX),
                },
            )
        })
        .collect();
    Ok(page_of_fetched(fetched, limit, None))
}

/// After the scheduler started: a live background job whose schedule is
/// gone (a crash between a slice's end and its re-arming) gets its next
/// slice now, so no job waits forever.
pub fn resume_orphans(state: &Arc<AppState>) {
    let live = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.bot_jobs().live(RunKind::Background.word()).ok())
        .unwrap_or_default();
    let now = state.notifier.clock().now;
    for job in live {
        let armed = job.schedule_id.as_deref().is_some_and(|id| {
            state.storage.lock().is_ok_and(|storage| {
                storage
                    .schedules()
                    .get(id)
                    .ok()
                    .flatten()
                    .is_some_and(|row| row.ended_ms.is_none())
            })
        });
        if !armed && let Err(error) = arm(state, &job.id, now) {
            tracing::warn!(?error, "bot job: couldn't arm its next slice");
        }
    }
}

#[cfg(test)]
#[path = "background_tests.rs"]
mod tests;
