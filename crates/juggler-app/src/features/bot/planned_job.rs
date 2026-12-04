//! Item 1 of the coordinator's 2026-12-03 round: **a background job on a
//! code-planned model runs as planned slices.** Code's plan for the job's
//! question ([`super::planned::job_plan`]: the turn's own reads, and for a
//! summary each session found read one by one) is split across slices,
//! [`READS_PER_SLICE`] reads each, every read kept as a step with what it
//! said; the slice after the last read (or the one that ran it) has the
//! model write the answer from all of it, through the checked writer a turn
//! uses, in lane 4 under the step's ticket. The result is posted to the
//! job's topic and told calmly, as a free-loop job's is (§6.6).
//!
//! Resume (§6.4) is the free loop's: the issued handles and each step's
//! words are read back from the job's row and steps.

use std::sync::Arc;
use std::time::Instant;

use juggler_core::storage::memory::bot_jobs::BotJobRow;

use super::agent::{Carried, Outcome, RunEnd, RunSink};
use super::background::{BotRunChanged, JobSink, StepDeadline};
use super::dto::{BotLooked, BotOutcome, BotRef};
use super::history::{Meta, shown_text};
use super::model::BotModel;
use crate::error::AppResult;
use crate::features::ai::tools::RefTable;
use crate::state::AppState;

/// The reads one slice runs.
pub const READS_PER_SLICE: usize = 3;

/// One planned slice of `job` (its row read, its model checked, its
/// state told running by [`super::background::slice`]).
///
/// # Errors
///
/// Storage; the scheduler not running when it re-arms.
pub fn slice(
    state: &Arc<AppState>,
    job: &BotJobRow,
    model: &dyn BotModel,
    world: &super::world::World,
    carried: Carried,
) -> AppResult<()> {
    let now = state.notifier.clock().now;
    let reading = super::question::read(&job.goal);
    let chips = carried.refs.chips().to_vec();
    let mut refs: RefTable = carried.refs;
    let mut said: Vec<String> = carried.earlier;
    let done = usize::try_from(carried.done).unwrap_or(usize::MAX);
    let plan = super::planned::job_plan(&job.goal, &reading, &chips, &refs).unwrap_or_default();
    let asking = super::running::shared().begin(Some(&job.id));
    let slice_ends = Instant::now() + super::background::SLICE_WALL;
    let stop = asking.stop().until(slice_ends);
    let reads = super::tools::app_reads::AppReads::new(state, now);
    let words = vec![job.goal.clone()];
    let status = model.status();
    let base = super::planned::Base {
        reads: &reads,
        on_device: crate::features::ai::models::Engine::named_on_this_computer(
            status.engine.as_deref(),
        ),
        last_messages: crate::features::conversations::last_messages::enabled(state),
        stop: &stop,
        now_ms: now,
        lang: reading.lang,
        user_words: &words,
    };
    let next: Vec<_> = plan
        .calls
        .iter()
        .skip(done)
        .take(READS_PER_SLICE)
        .cloned()
        .collect();
    let mut steps = Vec::new();
    if !next.is_empty() {
        let chunk = super::planned::Plan {
            calls: next,
            ..super::planned::Plan::default()
        };
        let live = (job.id.clone(), job.conversation_id.clone());
        let (ran, _, _) = super::planned::run(&chunk, &base, &mut refs, (Some(&live), done));
        let mut sink = JobSink { state, job };
        for step in &ran {
            sink.step(step);
            said.extend(
                step.summary
                    .iter()
                    .flat_map(|s| s.lines().map(str::to_owned)),
            );
        }
        steps = ran;
    }
    if stop.stopped() {
        drop(asking);
        return Ok(());
    }
    let total = done + steps.len();
    let more = super::planned::job_plan(&job.goal, &reading, &chips, &refs)
        .is_some_and(|p| p.calls.len() > total);
    let mut used = carried.used;
    used.steps = u32::try_from(total).unwrap_or(u32::MAX);
    used.tools = used.steps;
    let end = RunEnd {
        outcome: Outcome::Sliced,
        records_checked: u32::try_from(refs.issued()).unwrap_or(u32::MAX),
        steps,
        used,
        refs,
        model_name: status.model_name.clone(),
        draft: None,
        notes: Vec::new(),
    };
    if more {
        drop(asking);
        super::background::keep_progress(state, job, &end, "running", now)?;
        super::background::tell(&BotRunChanged {
            run_id: job.id.clone(),
            conversation_id: job.conversation_id.clone(),
            state: "running".to_owned(),
            step: None,
        });
        return super::background::arm(
            state,
            &job.id,
            now.saturating_add(super::background::NEXT_SLICE_MS),
        );
    }
    // Every read ran: the model writes from all of it.
    let stepped = StepDeadline {
        inner: model,
        slice_ends,
    };
    let answered = write(state, job, &stepped, world, (&reading, &said, &plan));
    drop(asking);
    if stop.stopped() {
        return Ok(());
    }
    super::background::keep_progress(state, job, &end, "running", now)?;
    post(state, job, &answered, &end, total)
}

/// The writer's answer from what the job's reads said, as a turn's planned
/// answer is written ([`super::commands::counted_reading`]).
fn write(
    state: &Arc<AppState>,
    job: &BotJobRow,
    model: &dyn BotModel,
    world: &super::world::World,
    (reading, said, plan): (&super::question::Reading, &[String], &super::planned::Plan),
) -> super::answer::Answer {
    let mut world = world.clone();
    let chips: Vec<BotRef> = refs_of(job);
    let scope = chips.iter().find_map(BotRef::as_scope);
    let connected = crate::features::ai::world::assemble::assemble(
        state,
        &crate::features::ai::world::assemble::Ask {
            question: &job.goal,
            world: &world,
            rows: &[],
            topic: None,
            recent: &[],
        },
    );
    let environment = super::environment::Environment::gather(state, world.now_ms);
    let count_of = plan
        .calls
        .iter()
        .find(|c| c.tool == "count")
        .and_then(|c| c.args["of"].as_str());
    let (counted, reading) = super::commands::counted_reading(
        state,
        &job.goal,
        reading.clone(),
        (plan.as_count, count_of),
        &mut world,
    );
    super::answer::answer(
        model,
        &super::answer::Asked {
            question: counted.as_deref().unwrap_or(&job.goal),
            reading: &reading,
            world: &world,
            scope: scope.as_ref(),
            again: false,
            memory: &[],
            history: &[],
            connected: &connected,
            memories: &[],
            environment: Some(&environment),
            extra: said,
            from_reads: plan.from_reads,
        },
    )
}

/// The job's chips as the turn kept them.
fn refs_of(job: &BotJobRow) -> Vec<BotRef> {
    let chips: Vec<crate::features::ai::tools::Issued> =
        serde_json::from_str(&job.refs).unwrap_or_default();
    chips
        .into_iter()
        .map(|c| BotRef {
            kind: c.kind,
            id: c.id,
            name: c.name,
            at: 0,
        })
        .collect()
}

/// The answer posted as the job's own turn, and told (§6.6).
fn post(
    state: &Arc<AppState>,
    job: &BotJobRow,
    answered: &super::answer::Answer,
    end: &RunEnd,
    steps: usize,
) -> AppResult<()> {
    let outcome = answered.outcome.unwrap_or(BotOutcome::Failed);
    let rows = match outcome {
        BotOutcome::Answered | BotOutcome::DontKnow => answered
            .found
            .as_ref()
            .map(|f| f.rows.clone())
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let mut meta = Meta {
        refs: refs_of(job),
        lang: super::question::read(&job.goal).lang,
        ..Meta::default()
    };
    super::commands::keep_in_meta(&mut meta, answered);
    meta.looked = Some(BotLooked {
        reach: "run".to_owned(),
        scope: None,
        memories: 0,
        run: Some(job.id.clone()),
        steps: Some(u32::try_from(steps).unwrap_or(u32::MAX)),
        records: Some(end.records_checked),
        counted: None,
    });
    let text = shown_text(answered.written.as_ref())
        .or_else(|| answered.general.as_ref().map(|g| g.text.clone()));
    let (run_state, code) = if outcome == BotOutcome::Failed {
        ("failed", "failed")
    } else {
        ("done", "answered")
    };
    let now = state.notifier.clock().now;
    super::background::post(
        state,
        job,
        outcome,
        text.as_deref(),
        &rows,
        &meta,
        (run_state, code, None),
        now,
    )?;
    super::background::notify(state, job, run_state == "done");
    Ok(())
}
