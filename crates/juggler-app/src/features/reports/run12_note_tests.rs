//! 0.5.10 (the coordinator's decision, fix 5): on Apple's 4096-token
//! window the report loop's goal share was filled by the briefing
//! question, "Asked about", "Now" and "This Mac", and a send-back note
//! went out as a bare "…": the retry never learned why its draft was
//! refused. The note now outranks the goal's other lines; its reason and
//! the part named are never cut.

#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use crate::features::ai::{broker::Lane, engine::Request, run::AiFailure};
use crate::features::bot::fake::{Fake, ScriptStep};

/// Every project's first draft claims an act no tool did (sent back);
/// the retry writes a plain briefing.
fn refusing_first() -> Fake {
    Fake::stepping(Box::new(move |request: &Request| {
        let text = if request.prompt.contains("Note from AI Juggler") {
            "The project moved today."
        } else {
            "I stopped \u{201c}calendar-sync\u{201d} for you and closed every task in the project."
        };
        ScriptStep::Text(text.to_owned())
            .draft()
            .map(|d| d.text)
            .map_err(|_: AiFailure| AiFailure::TimedOut)
    }))
}

/// The briefing loop on the 4096 budget: each retry's prompt carries the
/// send-back's whole reason, and no note is a bare "…".
#[test]
fn run_12_the_briefing_loops_retry_keeps_the_whole_note() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    crate::features::bot::real_model_tests::beta_on(&state.storage.lock().unwrap());
    let seed = super::report_day::seed(super::report_day::Variant::Plain);
    let model = refusing_first();
    assert_eq!(model.window, 4096);
    let _ = super::runtime::AgentDrafter::new(&state, &model, Lane::Background, seed.due.end_ms)
        .in_zone(jiff::tz::TimeZone::UTC)
        .routed(&seed, None);
    crate::features::bot::agent::run12_tests::retries_keep_the_whole_note(&model);
}
