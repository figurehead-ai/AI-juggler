//! 0.5.6 (the maintainer's ruling: model reasoning on every engine,
//! Apple's included): the loop is Bot's only path, so every question is
//! asked through it on this Mac's real Apple engine, and its latency is
//! part of the gate: the time to the first step and to the answer, per
//! question. Each answer is printed as one JSON line for the walk to read
//! by hand; nothing of the user's is read (a temporary data folder).
//!
//! ```text
//! AIJ_APPLE_AI_HELPER=<built helper> cargo test --offline -p juggler-app --lib \
//!   features::bot::real_model_loop_tests -- --ignored --nocapture --test-threads=1
//! ```
//!
//! `AIJ_LOOP_ONLY="question|question"` asks just those.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use crate::features::ai::service::Service;
use crate::features::bot::dto::BotOutcome;

/// The maintainer's questions (the 0.5.6 findings; the first two are
/// shortened there, so these are their words as far as the findings
/// quote them), then the gate's first five and the counts it asks.
pub const QUESTIONS: [&str; 12] = [
    "How many pools are there?",
    "Tell me how bot reports are built and when they come",
    "What's in your memory?",
    "What is the short and long term memory of AI Juggler bot?",
    "what is 3+5",
    "which model are you",
    "what are my sessions",
    "what needs me",
    "flurble wibbit quantum toaster?",
    "How many accounts are there in total?",
    "How many tasks are blocked?",
    "what time is it",
];

fn ask(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    question: &str,
) -> serde_json::Value {
    crate::features::bot::commands::bot_new_topic_impl(state).unwrap();
    let model = super::real_model_tests::Watched::new(service, state);
    let turn = crate::features::bot::commands::bot_ask_with(
        state,
        &super::real_model_tests::input(question, None),
        &model,
    )
    .unwrap();
    let answer_ms = model.started.elapsed().as_millis();
    let steps = model.seen.borrow();
    // Each kept step's tool and outcome (a refusal's code).
    let outcomes: Vec<String> = turn
        .looked
        .run
        .as_deref()
        .and_then(|run| state.storage.lock().ok()?.bot_jobs().steps(run, 0, 50).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|s| format!("{}:{}", s.tool.unwrap_or_default(), s.outcome))
        .collect();
    serde_json::json!({
        "question": question,
        "outcome": turn.outcome.code(),
        "words": super::real_model_tests::words_of(&turn),
        "rows": turn.rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
        "failure": turn.failure,
        "first_step_ms": steps.first().map(|one| one.ms),
        "answer_ms": answer_ms,
        "steps": steps.iter().map(|one| serde_json::json!({"ms": one.ms, "wrote": one.written})).collect::<Vec<_>>(),
        "outcomes": outcomes,
        "answered": matches!(turn.outcome, BotOutcome::Answered | BotOutcome::General),
    })
}

/// Every question through the loop on Apple's model, timed; prints one
/// JSON line each and the tally. A verdict is read by hand (the gate).
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.6's loop gate"]
fn bot_answers_through_the_loop_on_the_real_model() {
    let (_dir, state) = super::real_model_tests::count_state();
    let service = super::real_model_tests::service();
    let only = std::env::var("AIJ_LOOP_ONLY").ok();
    let questions: Vec<&str> = match only.as_deref() {
        Some(list) => list.split('|').collect(),
        None => QUESTIONS.to_vec(),
    };
    let mut answered = 0;
    for question in &questions {
        let line = ask(&state, &service, question);
        if line["answered"].as_bool() == Some(true) {
            answered += 1;
        }
        println!("loop: {line}");
    }
    service.release();
    println!(
        "loop: {answered} of {} answered (read each by hand)",
        questions.len()
    );
}
