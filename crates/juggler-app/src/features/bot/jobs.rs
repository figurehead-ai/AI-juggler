//! ADR-0040 §6.1 and §6.2 (AJ-E3836, step 13): Bot's runs kept in
//! `bot_jobs` and `bot_job_steps` (V59). The agent loop writes nothing
//! ([`super::agent::RunSink`]); this module keeps what a run did, marks
//! the foreground runs a closed app left `interrupted` at start, and
//! deletes the runs that read agents' words when Last messages is turned
//! off. Clearing the chat cascades through the conversation, a Forget
//! reaches the runs naming its subject and backups treat runs as the
//! conversations they belong to (`juggler_core::storage::memory::bot_jobs`).
//!
//! A foreground run never resumes (§6.2), so its steps are written with
//! its turn when it ends; a background job (step 16) writes each step as
//! it ends.

use std::sync::Arc;

use juggler_core::storage::memory::bot_jobs::{BotJobProgress, BotStepRow, NewBotJob};
use serde::Serialize;

use super::agent::budget::{Budget, RunKind};
use super::agent::{Goal, Outcome, RunEnd, StepRecord};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// A fresh run id: `j-`, the time, a counter and random bits, in hex.
#[must_use]
pub fn fresh_id(now_ms: i64) -> String {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut extra = [0_u8; 4];
    let _ = getrandom::fill(&mut extra);
    format!(
        "j-{:011x}{:04x}{:02x}{:02x}{:02x}{:02x}",
        now_ms.max(0),
        n & 0xffff,
        extra[0],
        extra[1],
        extra[2],
        extra[3]
    )
}

/// At start (§6.2): turn and sub runs never outlive the app; any still
/// live is marked `interrupted:app_closed`.
pub fn at_start(state: &Arc<AppState>) {
    let now = state.notifier.clock().now;
    if let Ok(storage) = state.storage.lock()
        && let Err(error) = storage.bot_jobs().interrupt_foreground(now)
    {
        tracing::warn!(?error, "bot runs: couldn't mark the interrupted ones");
    }
}

/// Last messages turned off (ADR-0037 §1.6): the runs that read agents'
/// words go.
pub fn last_messages_off(state: &Arc<AppState>) {
    if let Ok(storage) = state.storage.lock()
        && let Err(error) = storage.bot_jobs().delete_with_agent_words()
    {
        tracing::warn!(
            ?error,
            "bot runs: couldn't delete the ones with agents' words"
        );
    }
}

/// The issued table as kept: ids, kinds and handles only.
#[derive(Serialize)]
struct IssuedKept<'a> {
    handle: String,
    kind: crate::features::ai::tools::RefKind,
    id: &'a str,
}

/// A run's progress row in `state`: the refs it issued and its notes as
/// written (JSON), what it used and read, and whether it read agents' words
/// (now, or `agent_words_before`).
pub(super) fn progress<'a>(
    end: &RunEnd,
    state: &'a str,
    issued: &'a str,
    scratchpad: &'a str,
    agent_words_before: bool,
    now: i64,
) -> BotJobProgress<'a> {
    BotJobProgress {
        state,
        issued,
        scratchpad,
        used_steps: i64::from(end.used.steps),
        used_tools: i64::from(end.used.tools),
        used_tokens: i64::from(end.used.tokens),
        used_ms: i64::try_from(end.used.ms).unwrap_or(i64::MAX),
        records_checked: i64::from(end.records_checked),
        has_agent_words: agent_words_before || end.steps.iter().any(|s| s.untrusted),
        now_ms: now,
    }
}

/// A step as its row.
#[must_use]
pub fn step_row(job_id: &str, step: &StepRecord, at_ms: i64) -> BotStepRow {
    BotStepRow {
        job_id: job_id.to_owned(),
        seq: i64::from(step.seq),
        kind: step
            .kind
            .map_or("stop", super::agent::StepKind::word)
            .to_owned(),
        at_ms,
        ms: i64::try_from(step.ms).unwrap_or(i64::MAX),
        tool: step.tool.clone(),
        args: step.args.clone(),
        outcome: step.outcome.chars().take(64).collect(),
        refs: serde_json::to_string(&step.refs).unwrap_or_else(|_| "[]".to_owned()),
        count: step.count.map(i64::from),
        summary: step.summary.clone(),
        tokens_in: step.tokens_in.map(i64::from),
        tokens_out: step.tokens_out.map(i64::from),
        untrusted: step.untrusted,
    }
}

/// The run's state and outcome as kept.
const fn ended(outcome: &Outcome) -> (&'static str, &'static str) {
    match outcome {
        Outcome::Answered(_) => ("done", "answered"),
        Outcome::Unchecked(_) => ("done", "dont_know"),
        Outcome::Budget(_) => ("done", "budget"),
        Outcome::OfferJob => ("done", "offer_job"),
        Outcome::Stopped => ("stopped", "stopped"),
        Outcome::Failed(_) => ("failed", "failed"),
        Outcome::NoRow => ("done", "no_row"),
        Outcome::Sliced => ("running", "sliced"),
        Outcome::Paused => ("paused", "paused"),
    }
}

/// Keeps a finished run as `id` with its steps (§6.1): its row, each
/// step, and its end, the resume-only text emptied.
///
/// # Errors
///
/// Storage failures (an unknown topic or turn).
pub fn keep_run(
    state: &Arc<AppState>,
    id: &str,
    conversation_id: &str,
    turn_id: Option<&str>,
    kind: RunKind,
    goal: &Goal,
    end: &RunEnd,
) -> AppResult<()> {
    let now = state.notifier.clock().now;
    let refs: Vec<IssuedKept<'_>> = goal
        .chips
        .iter()
        .enumerate()
        .map(|(i, chip)| IssuedKept {
            handle: format!("@{}", i + 1),
            kind: chip.kind,
            id: chip.id.as_str(),
        })
        .collect();
    let issued: Vec<IssuedKept<'_>> = end
        .refs
        .rows()
        .enumerate()
        .map(|(i, row)| IssuedKept {
            handle: format!("r{}", i + 1),
            kind: crate::features::ai::tools::RefKind::of_row(row.kind),
            id: row.id.as_str(),
        })
        .collect();
    let budget = serde_json::to_string(&Budget::of(kind)).unwrap_or_else(|_| "{}".to_owned());
    let goal_text: String = goal.question.chars().take(super::agent::GOAL_MAX).collect();
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let repo = storage.bot_jobs();
    repo.insert(&NewBotJob {
        id,
        kind: kind.word(),
        parent_id: None,
        conversation_id,
        turn_id,
        state: "running",
        goal: &goal_text,
        refs: &serde_json::to_string(&refs).unwrap_or_else(|_| "[]".to_owned()),
        model: end.model_name.as_deref(),
        budget: &budget,
        now_ms: now,
    })
    .map_err(AppError::from)?;
    for step in &end.steps {
        repo.append_step(&step_row(id, step, now))
            .map_err(AppError::from)?;
    }
    repo.progress(
        id,
        &progress(
            end,
            "running",
            &serde_json::to_string(&issued).unwrap_or_else(|_| "[]".to_owned()),
            "[]",
            false,
            now,
        ),
    )
    .map_err(AppError::from)?;
    let (run_state, outcome) = ended(&end.outcome);
    let result = match &end.outcome {
        Outcome::Answered(checked) => serde_json::to_string(&serde_json::json!({
            "parts": checked.parts,
            "rows": checked.rows.iter().map(|r| serde_json::json!({"kind": r.kind, "id": r.id})).collect::<Vec<_>>(),
            "general": checked.general,
        }))
        .ok(),
        _ => None,
    };
    repo.end(id, run_state, outcome, result.as_deref(), now)
        .map_err(AppError::from)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::{at_start, keep_run, last_messages_off};
    use crate::features::ai::tools::registry::register_all;
    use crate::features::bot::agent::budget::RunKind;
    use crate::features::bot::agent::{Goal, NoSink, RunCx, run};
    use crate::features::bot::fake::{Fake, ScriptStep};
    use crate::features::bot::tools::tests::{Fixture, NOW, stop};

    /// A run is kept with its steps, its resume text emptied; a run that
    /// read agents' words goes when Last messages is turned off.
    #[test]
    fn a_finished_run_is_kept_with_its_steps() {
        let (_dir, state) = crate::features::bot::tests::state();
        let turn = state
            .storage
            .lock()
            .unwrap()
            .chat()
            .append(&juggler_core::storage::memory::NewTurn {
                at_ms: NOW,
                question: "is api working",
                outcome: "answered",
                shown: None,
                cites: "[]",
                entities: "{}",
                has_agent_words: false,
            })
            .unwrap();
        let fixture = Fixture::new();
        let registry = register_all().unwrap();
        let stop = stop();
        let goal = Goal {
            question: "is api working".to_owned(),
            ..Goal::default()
        };
        let fake = Fake::steps(vec![
            ScriptStep::call(
                "records",
                serde_json::json!({"action": "find", "words": "api"}),
            ),
            ScriptStep::answer(&[("\u{201c}api\u{201d} is working.", &["r1"])], true),
        ]);
        let cx = RunCx {
            reads: &fixture,
            registry: &registry,
            kind: RunKind::Turn,
            lane: None,
            on_device: true,
            last_messages: true,
            now_ms: NOW,
            stop: &stop,
            user_words: &[],
            drafts: true,
            budget: None,
        };
        let end = run(&cx, &goal, &fake, &mut NoSink);
        let id = super::fresh_id(NOW);
        keep_run(
            &state,
            &id,
            &turn.topic,
            Some(&turn.id),
            RunKind::Turn,
            &goal,
            &end,
        )
        .unwrap();
        let storage = state.storage.lock().unwrap();
        let kept = storage.bot_jobs().get(&id).unwrap().unwrap();
        assert_eq!(kept.state, "done");
        assert_eq!(kept.outcome.as_deref(), Some("answered"));
        assert_eq!(kept.records_checked, 1);
        assert!(kept.issued.contains("\"r1\""));
        let steps = storage.bot_jobs().steps(&id, 0, 100).unwrap();
        assert_eq!(steps.len(), end.steps.len());
        assert!(steps.iter().all(|s| s.summary.is_none()));
        drop(storage);
        at_start(&state);
        assert_eq!(
            state
                .storage
                .lock()
                .unwrap()
                .bot_jobs()
                .get(&id)
                .unwrap()
                .unwrap()
                .state,
            "done",
            "an ended run isn't touched at start"
        );
        last_messages_off(&state);
        assert!(
            state
                .storage
                .lock()
                .unwrap()
                .bot_jobs()
                .get(&id)
                .unwrap()
                .is_some()
        );
    }
}
