//! 0.5.8's smart context seeding (the real-model gate's fix round): the
//! asked kind's records by name, and an aside turn's card. Split from
//! `tests.rs` (the size budget); its helpers are shared.

use super::budget::RunKind;
use super::tests::{ASIDES, STUFF, aside_or_work, ask, ended_on, goal, web_asks};
use super::{Outcome, StepKind};
use crate::features::bot::fake::{Fake, ScriptStep};

/// 0.5.8 (the gate: "List my accounts." answered "You have 4 accounts."
/// with the names refused): a question that asks about a kind (the kind
/// registry, never a list of question words) starts with every record of
/// it by name, read by code and complete, handled. It is context only:
/// the model's loop still answers, in any language the registry knows.
#[test]
fn an_asked_kind_comes_in_by_name_and_the_loop_still_answers() {
    for question in ["List my sessions.", "Zeige meine Sitzungen."] {
        let fake = Fake::steps(vec![web_asks()]);
        let end = ask(&goal(question), &fake, RunKind::Turn);
        let told = fake.requests.borrow()[0].prompt.clone();
        assert!(
            told.contains("(read by code, complete: "),
            "{question}: {told}"
        );
        assert!(
            end.steps.iter().any(|s| s.line.key == "seeded_listing"),
            "What Bot looked at shows it"
        );
        assert!(
            end.steps.iter().any(|s| s.kind == Some(StepKind::Answer)),
            "the model still answers"
        );
    }
    // A question that names no kind gets no listing.
    let fake = Fake::steps(vec![web_asks()]);
    let _ = ask(&goal("what is 3+5"), &fake, RunKind::Turn);
    assert!(
        !fake.requests.borrow()[0]
            .prompt
            .contains("(read by code, complete: ")
    );
}

/// 0.5.8 (the gate: "what is 3+5" drafted "You have 4 accounts." off the
/// card, and the failed run ended on "You have 1 account."): a turn whose
/// meaning is aside keeps only the card's model line, and its failed run
/// never ends on a record count. A work turn's still does (class C), and
/// the loop runs either way.
#[test]
fn an_aside_turn_never_becomes_a_record_count() {
    let miscounts = || {
        Fake::steps(vec![
            ScriptStep::Text("You have 4321 pools.".to_owned()),
            ScriptStep::Text("You have 4321 pools.".to_owned()),
        ])
        .with_embedder(Box::new(aside_or_work))
    };
    let aside = miscounts();
    let end = ask(&goal(ASIDES[1]), &aside, RunKind::Turn);
    let told = aside.requests.borrow()[0].prompt.clone();
    assert!(
        !told.contains("pools 0"),
        "no counts beside an aside turn: {told}"
    );
    assert!(
        end.steps.iter().any(|s| s.kind == Some(StepKind::Answer)),
        "the model still answers"
    );
    if let Outcome::Answered(checked) = &end.outcome {
        assert!(
            !checked.parts.iter().any(|p| p.text.contains("pools")),
            "{:?}",
            checked.parts
        );
    }
    let work = miscounts();
    let end = ask(&goal(STUFF), &work, RunKind::Turn);
    assert!(work.requests.borrow()[0].prompt.contains("pools 0"));
    assert_eq!(ended_on(&end), "You have no pools.");
}
