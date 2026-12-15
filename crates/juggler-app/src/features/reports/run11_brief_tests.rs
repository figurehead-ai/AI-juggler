//! 0.5.10, run 11 of the real-model gate (the reports' Bot-loop briefing
//! test): the loop briefed 28 of 33 projects. Rosa's three report days
//! lost "tidewater-admin" to two `other_kind` refusals of its own
//! progress ("12 of 14 tasks done (86%)", "closed a task": the question
//! named only sessions, so tasks were "another kind"), and Priya's world
//! lost "alder-portal" to two `state` refusals ("waiting on you" of a
//! session that failed, which the briefing's own facts say "waits on the
//! user"). Each day is replayed here through the runtime's drafter on a
//! model that answers the loop in run 11's words: every project is
//! briefed by the loop.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test: a failed step fails the test"
)]

use crate::features::ai::broker::Lane;
use crate::features::ai::engine::Request;
use crate::features::ai::run::AiFailure;
use crate::features::bot::fake::{Fake, ScriptStep};

/// The project a loop request briefs (its question names it).
fn briefed(request: &Request, name: &str) -> bool {
    // The question is quoted in the prompt, its own quotes made plain.
    ["\u{201c}{}\u{201d}", "'{}'"].iter().any(|q| {
        request.prompt.contains(&format!(
            "Brief me on the project {}",
            q.replace("{}", name)
        ))
    })
}

/// A model that answers each project's loop with `drafts` (the project's
/// name, its sentences), and the structured call with nothing usable.
fn answering(drafts: &'static [(&'static str, &'static str)]) -> Fake {
    Fake::stepping(Box::new(move |request: &Request| {
        let text = drafts
            .iter()
            .find(|(name, _)| briefed(request, name))
            .map_or("{}", |(_, text)| text);
        ScriptStep::Text(text.to_owned())
            .draft()
            .map(|d| d.text)
            .map_err(|_: AiFailure| AiFailure::TimedOut)
    }))
}

/// How many of `seed`'s projects the loop briefed, of how many, and each
/// loop answer's verdict.
fn by_loop(
    state: &std::sync::Arc<crate::state::AppState>,
    seed: &super::model::Seed,
    model: &Fake,
) -> (usize, usize, Vec<String>) {
    let (_, route) =
        super::runtime::AgentDrafter::new(state, model, Lane::Background, seed.due.end_ms)
            .in_zone(jiff::tz::TimeZone::UTC)
            .routed(seed, None);
    (route.groups_by_loop, route.groups, route.judged)
}

/// Rosa's report day, in run 11's words for each project.
const ROSA: &[(&str, &str)] = &[
    (
        "tidewater-booking",
        "The session \u{201c}calendar-sync\u{201d} is waiting on your answer to: \u{201c}Google Calendar returns 403 for the shared calendar. Should I switch to a service account, or ask the owner to re-share it?\u{201d}",
    ),
    (
        "tidewater-admin",
        "\u{201c}tidewater-admin\u{201d} is moving with 12 of 14 tasks done (86%) showing the progress. \u{201c}export-bookings\u{201d} closed a task.",
    ),
    (
        "fernleaf-shop",
        "\u{201c}fernleaf-shop\u{201d} is moving, with \u{201c}lazy-images\u{201d} having its pull request merged. Its agent says the checkout page's images are left.",
    ),
];

/// Rosa's plain day and her unmerged one: tidewater-admin's progress is
/// its own, never another kind; all three projects are the loop's.
#[test]
fn run_11_a_projects_own_task_progress_is_briefed_by_the_loop() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    crate::features::bot::real_model_tests::beta_on(&state.storage.lock().unwrap());
    for seed in [
        super::report_day::seed(super::report_day::Variant::Plain),
        super::report_day::without_merge(super::report_day::Variant::Plain),
    ] {
        let model = answering(ROSA);
        let (done, of, judged) = by_loop(&state, &seed, &model);
        assert!(!judged.iter().any(|j| j == "other_kind"), "{judged:?}");
        assert_eq!((done, of), (3, 3), "{judged:?}");
    }
}

/// The check itself, in run 11's words: a briefing on a project that
/// says its tasks done, or a session closing a task, speaks of what was
/// asked; a briefing that speaks only of Accounts still doesn't.
#[test]
fn run_11_task_progress_answers_a_project_briefing() {
    use crate::features::bot::dto::BotWrittenPart;
    let part = |text: &str| BotWrittenPart {
        text: text.to_owned(),
        cites: Vec::new(),
    };
    let question = "Brief me on the project \u{201c}tidewater-admin\u{201d} from the facts above; call no tool. Name each session as written, in quotation marks.";
    for said in [
        "\u{201c}tidewater-admin\u{201d} is moving with 12 of 14 tasks done (86%) showing the progress.",
        "For \u{201c}tidewater-admin\u{201d}, \u{201c}export-bookings\u{201d} closed a task.",
    ] {
        assert!(
            !crate::features::bot::agent::asked::speaks_of_other_kinds(&[part(said)], question),
            "{said}"
        );
    }
    assert!(crate::features::bot::agent::asked::speaks_of_other_kinds(
        &[part("Two accounts are near their limit.")],
        question
    ));
}

/// Priya's world (missed in runs 10 and 11): "alder-portal"'s failed
/// session said to wait on her, as its facts say, is the loop's.
#[test]
fn run_11_a_failed_session_waits_on_the_user_in_its_briefing() {
    const PRIYA: &[(&str, &str)] = &[
        (
            "birch-mobile-api",
            "\u{201c}push-notifs\u{201d} is waiting on your answer in \u{201c}birch-mobile-api\u{201d}.",
        ),
        (
            "alder-portal",
            "\u{201c}alder-portal\u{201d} needs you: \u{201c}sso-bug\u{201d} stopped with an error and is waiting on you.",
        ),
    ];
    let (fix, day) = super::real_model_brief_tests::persona_day("priya");
    let model = answering(PRIYA);
    let (done, of, judged) = by_loop(&fix.state, &day.seed, &model);
    assert!(!judged.iter().any(|j| j == "state"), "{judged:?}");
    assert_eq!((done, of), (2, 2), "{judged:?}");
}
