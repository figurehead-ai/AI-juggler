//! ADR-0040 §6 (AJ-E3836 step 16): background jobs on the fake engine:
//! slices that keep every step, a resume that rebuilds what a step reads
//! from the store, the pause's one `wait` step, Stop by id, the ends that
//! say why, and the result posted into the job's own topic.

#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use std::sync::Arc;

use juggler_core::storage::memory::NewTurn;

use super::{BotJob, HANDLER, slice, start_on, stop};
use crate::features::ai::run::AiFailure;
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::schedule::registry::ScheduleHandler as _;
use crate::state::AppState;

const MODEL: &str = "apple-on-device";

/// A state with the scheduler's handlers installed and one turn asked;
/// the turn's id and its topic.
fn asked(question: &str) -> (tempfile::TempDir, Arc<AppState>, String, String) {
    let (dir, state) = crate::features::bot::tests::state();
    let _ = state
        .schedules
        .install(crate::features::schedule::handlers());
    let now = state.notifier.clock().now;
    let turn = state
        .storage
        .lock()
        .unwrap()
        .chat()
        .append(&NewTurn {
            at_ms: now,
            question,
            outcome: "dont_know",
            shown: None,
            cites: "[]",
            entities: "{}",
            has_agent_words: false,
        })
        .unwrap();
    (dir, state, turn.id, turn.topic)
}

fn notes(n: usize) -> Vec<ScriptStep> {
    (1..=n)
        .map(|i| {
            ScriptStep::call(
                "note",
                serde_json::json!({ "text": format!("read part {i}"), "refs": [] }),
            )
        })
        .collect()
}

fn job(state: &AppState, id: &str) -> juggler_core::storage::memory::bot_jobs::BotJobRow {
    state
        .storage
        .lock()
        .unwrap()
        .bot_jobs()
        .get(id)
        .unwrap()
        .unwrap()
}

/// §6.3 and §6.4: the job runs in slices of 8 model steps, each step kept
/// as it ends; the next slice rebuilds the notes, the handles and what
/// was used from the store (a restart reads nothing else), and the job's
/// result is posted as its own turn in its topic, the resume-only text
/// emptied.
#[test]
fn a_job_runs_in_slices_resumes_from_the_store_and_posts_its_result() {
    let (_dir, state, turn, topic) = asked("summarize what my sessions did today");
    let id = start_on(&state, &turn, Some(MODEL.to_owned())).unwrap();
    let started = job(&state, &id);
    assert_eq!(
        (started.kind.as_str(), started.state.as_str()),
        ("background", "queued")
    );
    assert_eq!(started.goal, "summarize what my sessions did today");
    let first_schedule = started.schedule_id.clone().unwrap();
    let mut script = notes(10);
    script.push(ScriptStep::answer(&[("Done reading.", &[])], false));
    let fake = Fake::steps(script).with_window(8192);
    let now = state.notifier.clock().now;
    slice(&state, &id, &fake, now).unwrap();
    let after_one = job(&state, &id);
    assert_eq!(after_one.state, "running", "{after_one:?}");
    assert_eq!(after_one.used_steps, 8, "one slice: 8 model steps");
    assert!(after_one.scratchpad.contains("read part 8"));
    assert_ne!(
        after_one.schedule_id.as_deref(),
        Some(first_schedule.as_str()),
        "re-armed"
    );
    let kept = state
        .storage
        .lock()
        .unwrap()
        .bot_jobs()
        .steps(&id, 0, 100)
        .unwrap();
    assert_eq!(
        kept.len(),
        16,
        "each model step and its note, kept as they ended"
    );
    assert!(kept.iter().map(|s| s.seq).eq(1..=16));
    // The next slice: what a step reads comes back from the store.
    slice(&state, &id, &fake, now).unwrap();
    let last = fake.requests.borrow().last().unwrap().prompt.clone();
    assert!(last.contains("read part 10"), "{last}");
    let done = job(&state, &id);
    assert_eq!(
        (done.state.as_str(), done.outcome.as_deref()),
        ("done", Some("answered"))
    );
    assert_eq!(done.scratchpad, "[]", "the resume-only text emptied");
    let steps = state
        .storage
        .lock()
        .unwrap()
        .bot_jobs()
        .steps(&id, 0, 100)
        .unwrap();
    assert!(steps.iter().all(|s| s.summary.is_none()));
    assert!(
        steps
            .iter()
            .map(|s| s.seq)
            .eq(1..=i64::try_from(steps.len()).unwrap())
    );
    let posted = done.turn_id.unwrap();
    let turn_now = state
        .storage
        .lock()
        .unwrap()
        .chat()
        .turn(&posted)
        .unwrap()
        .unwrap();
    assert_eq!(turn_now.topic, topic, "posted into the job's own topic");
    assert_eq!(turn_now.shown.as_deref(), Some("Done reading."));
}

/// §6.3: a step still waiting at its ticket's deadline pauses the job
/// with one `wait` step, never a second in a row, and the job is asked
/// again later, not failed.
#[test]
fn a_paused_step_writes_one_wait_step_and_the_job_goes_on_later() {
    let (_dir, state, turn, _) = asked("go through every session");
    let id = start_on(&state, &turn, Some(MODEL.to_owned())).unwrap();
    let fake = Fake::steps(vec![ScriptStep::Fail(AiFailure::TimedOut)]).with_window(8192);
    let now = state.notifier.clock().now;
    slice(&state, &id, &fake, now).unwrap();
    slice(&state, &id, &fake, now).unwrap();
    let paused = job(&state, &id);
    assert_eq!(paused.state, "paused");
    assert!(paused.ended_ms.is_none());
    assert_eq!(paused.used_steps, 0, "a step that never ran isn't counted");
    let steps = state
        .storage
        .lock()
        .unwrap()
        .bot_jobs()
        .steps(&id, 0, 100)
        .unwrap();
    let kinds: Vec<&str> = steps.iter().map(|s| s.kind.as_str()).collect();
    assert_eq!(kinds, ["wait"]);
}

/// §6.4: Stop by id ends the job, removes its schedule and tells its
/// topic "Stopped"; a stopped job is never run again.
#[test]
fn stop_ends_a_job_by_id_and_removes_its_schedule() {
    let (_dir, state, turn, topic) = asked("compare my two web sessions");
    let id = start_on(&state, &turn, Some(MODEL.to_owned())).unwrap();
    let schedule = job(&state, &id).schedule_id.unwrap();
    assert!(stop(&state, &id).unwrap());
    let stopped = job(&state, &id);
    assert_eq!(stopped.state, "stopped");
    assert!(
        state
            .storage
            .lock()
            .unwrap()
            .schedules()
            .get(&schedule)
            .unwrap()
            .is_none(),
        "its schedule removed"
    );
    let posted = state
        .storage
        .lock()
        .unwrap()
        .chat()
        .turn(stopped.turn_id.as_deref().unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        (posted.outcome.as_str(), posted.topic.as_str()),
        ("stopped", topic.as_str())
    );
    assert!(!stop(&state, &id).unwrap(), "already ended");
    let fake = Fake::steps(notes(1));
    slice(&state, &id, &fake, state.notifier.clock().now).unwrap();
    assert_eq!(fake.calls.get(), 0, "an ended job never runs again");
}

/// §6.4: a job whose pinned model isn't Bot's now, or older than a day,
/// ends with one plain sentence in its topic instead of resuming.
#[test]
fn a_job_on_another_model_or_too_old_ends_with_a_sentence() {
    let (_dir, state, turn, _) = asked("summarize today");
    let id = start_on(&state, &turn, Some("another-model".to_owned())).unwrap();
    let fake = Fake::steps(notes(1));
    slice(&state, &id, &fake, state.notifier.clock().now).unwrap();
    let ended = job(&state, &id);
    assert_eq!(ended.outcome.as_deref(), Some("interrupted:model_changed"));
    assert_eq!(fake.calls.get(), 0);
    let said = state
        .storage
        .lock()
        .unwrap()
        .chat()
        .turn(ended.turn_id.as_deref().unwrap())
        .unwrap()
        .unwrap()
        .shown
        .unwrap();
    assert!(
        said.ends_with("couldn't go on: the AI model changed."),
        "{said}"
    );
    let id = start_on(&state, &turn, Some(MODEL.to_owned())).unwrap();
    let later = state.notifier.clock().now + super::RESUME_WITHIN_MS + 1;
    slice(&state, &id, &fake, later).unwrap();
    assert_eq!(
        job(&state, &id).outcome.as_deref(),
        Some("interrupted:too_long_paused")
    );
}

/// ADR-0039 §4: the schedule carries the job's id and nothing else.
#[test]
fn the_handler_takes_only_a_jobs_id() {
    let handler = BotJob;
    assert_eq!(handler.id(), HANDLER);
    assert_eq!(
        handler.validate(&serde_json::json!({ "job_id": "j-1a2b" })),
        Ok(())
    );
    assert_eq!(
        handler.validate(&serde_json::json!({ "job_id": "rm -rf /" })),
        Err("job_id")
    );
    assert_eq!(
        handler.validate(&serde_json::json!({ "job_id": "j-1", "goal": "x" })),
        Err("payload")
    );
    assert!(!handler.user_made());
}
