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
//! `AIJ_LOOP_ONLY="question|question"` asks just those (each a new
//! conversation, no screen); `AIJ_LOOP_SET=maintainer|questions|memory`
//! asks one set.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use crate::features::ai::service::Service;
use crate::features::bot::dto::BotOutcome;

/// The maintainer's own four, word for word (typos kept), in order: the
/// second asked from the Bot reports feed (`here` = that screen), the
/// fourth a follow-up to the third in the same conversation.
/// `(question, here screen, follow-up)`.
pub const MAINTAINER: [(&str, Option<&str>, bool); 4] = [
    ("How many pools are there ?", None, false),
    (
        "Tell me how how is bot reports in the feed constructed what is its schedule?",
        Some("Bot reports"),
        false,
    ),
    ("Whats in your memory?", None, false),
    (
        "I meant what is in your short and long term memory of AI juggler bot?",
        None,
        true,
    ),
];

/// Remember and Forget in the user's own phrasings (the model's tools,
/// no keyword route), memory read back after each: one conversation, then
/// a new one to see the forgotten item gone.
pub const MEMORY: [(&str, Option<&str>, bool); 6] = [
    ("keep in mind that I like short answers", None, false),
    (
        "note that the staging pool is only for experiments",
        None,
        true,
    ),
    ("What's in your memory?", None, true),
    ("forget that I like short answers", None, true),
    ("don't forget I review pull requests on Fridays", None, true),
    ("What's in your memory?", None, false),
];

/// The coordinator's 19th (what needs the user, seeded like every smart
/// context section): asked from Home, where it comes in whatever the
/// words; its words alone don't bring it in, and the model may read it.
pub const FROM_HOME: [(&str, Option<&str>, bool); 1] =
    [("anything for me to look at?", Some("Home"), false)];

/// The gate's first five and the counts it asks, each a new conversation.
pub const QUESTIONS: [&str; 8] = [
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
    (question, here, follow_up): (&str, Option<&str>, bool),
) -> serde_json::Value {
    if !follow_up {
        crate::features::bot::commands::bot_new_topic_impl(state).unwrap();
    }
    let model = super::real_model_tests::Watched::new(service, state);
    let mut input = super::real_model_tests::input(question, None);
    input.here = here.map(|screen| crate::features::bot::dto::BotHere {
        screen: screen.to_owned(),
        ..crate::features::bot::dto::BotHere::default()
    });
    let turn = crate::features::bot::commands::bot_ask_with(state, &input, &model).unwrap();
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
        "here": here,
        "follow_up": follow_up,
        "outcome": turn.outcome.code(),
        "words": super::real_model_tests::words_of(&turn),
        "rows": turn.rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
        "memory": turn.memory,
        "shortcut": turn.shortcut,
        "failure": turn.failure,
        "first_step_ms": steps.first().map(|one| one.ms),
        "answer_ms": answer_ms,
        "steps": steps.iter().map(|one| serde_json::json!({"ms": one.ms, "wrote": one.written})).collect::<Vec<_>>(),
        "outcomes": outcomes,
        "answered": matches!(turn.outcome, BotOutcome::Answered | BotOutcome::General),
        // `AIJ_LOOP_DUMP=1`: the first step's words, to read what it was given.
        "sent": std::env::var_os("AIJ_LOOP_DUMP").and(steps.first()).map(|one| format!("{}\n---\n{}", one.request.instructions, one.request.prompt)),
    })
}

/// Every question through the loop on Apple's model, timed; prints one
/// JSON line each and the tally. A verdict is read by hand (the gate).
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.6's loop gate"]
fn bot_answers_through_the_loop_on_the_real_model() {
    let (_dir, state) = super::real_model_tests::count_state();
    let service = super::real_model_tests::service();
    // An engine set up, as in the app while Bot answers: Bot's Beta on
    // and Settings › AI › Models reading the engine that answers ("which
    // model are you" reads what the app says).
    super::real_model_tests::beta_on(&state.storage.lock().unwrap());
    crate::features::ai::service::share_for_test(super::real_model_tests::service());
    let only = std::env::var("AIJ_LOOP_ONLY").ok();
    let questions: Vec<(&str, Option<&str>, bool)> = match only.as_deref() {
        Some(list) => list.split('|').map(|q| (q, None, false)).collect(),
        None => {
            // `AIJ_LOOP_SET=maintainer|questions|memory` asks one set.
            let set = std::env::var("AIJ_LOOP_SET").unwrap_or_default();
            let wants = |name: &str| set.is_empty() || set == name;
            let mut all = Vec::new();
            if wants("maintainer") {
                all.extend(MAINTAINER);
            }
            if wants("questions") {
                all.extend(QUESTIONS.into_iter().map(|q| (q, None, false)));
                all.extend(FROM_HOME);
            }
            if wants("memory") {
                all.extend(MEMORY);
            }
            all
        }
    };
    let mut answered = 0;
    for question in &questions {
        let line = ask(&state, &service, *question);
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
