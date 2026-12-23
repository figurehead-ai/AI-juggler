//! Bot v3 §3.6 in a chat turn's answer step ([`super::ending`]'s tiers):
//! one budget of two redrafts, which draft ships, and the lines earlier
//! turns were given, read again by key.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use super::budget::RunKind;
use super::judged::record::{Line, Section};
use super::tests::{ask, ask_waited, ask_waited_in, goal};
use super::{Outcome, RunEnd, StepKind};
use crate::features::ai::tools::RefKind;
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::bot::given_before::{GivenBefore, Source};
use crate::features::bot::talked::Thread;

/// Each answer step's outcome, in order.
fn answer_steps(end: &RunEnd) -> Vec<&str> {
    end.steps
        .iter()
        .filter(|s| s.kind == Some(StepKind::Answer))
        .map(|s| s.outcome.as_str())
        .collect()
}

/// What the answer shown says.
fn shown(end: &RunEnd) -> String {
    match &end.outcome {
        Outcome::Answered(checked) => checked
            .parts
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
        other => panic!("not answered: {other:?}"),
    }
}

/// The fixture's Account "team" (42% used of its 5-hour window), as the
/// record's line an earlier turn was given, saying `used`% used then.
fn team_given(used: u32) -> GivenBefore {
    let mut team = crate::features::bot::tools::tests::world()
        .accounts
        .into_iter()
        .find(|a| a.id == "team")
        .unwrap();
    team.used_percent = Some(used);
    for w in &mut team.windows {
        w.used_percent = used;
    }
    GivenBefore {
        source: Source::Record {
            kind: RefKind::Account,
            id: "team".to_owned(),
        },
        line: Line {
            section: Section::Result("account".to_owned()),
            text: super::prompt::row_line("r2", &team, crate::features::bot::tools::tests::NOW, 0),
            frames: Vec::new(),
            parent: String::new(),
        },
    }
}

fn says(text: &str) -> ScriptStep {
    ScriptStep::answer(&[(text, &[])], false)
}

/// A notes-only first draft (our own code said), then two drafts each
/// with a figure nothing holds: the first draft ships, never the last
/// resort.
#[test]
fn a_notes_only_first_draft_ships_when_both_redrafts_are_hard() {
    let fake = Fake::steps(vec![
        says("I looked that up in smart_context."),
        says("You have 977 sessions open."),
        says("You have 977 sessions open."),
    ]);
    let end = ask(&goal("what's open?"), &fake, RunKind::Turn);
    assert_eq!(
        answer_steps(&end),
        [
            "judged_note",
            "judged_hard",
            "judged_hard",
            "answer_kept_draft"
        ]
    );
    assert_eq!(shown(&end), "I looked that up in smart_context.");
}

/// Two redrafts in all: a third faulted draft is never asked for.
#[test]
fn a_turn_asks_for_two_redrafts_in_all() {
    let fake = Fake::steps(vec![says("You have 977 sessions open.")]);
    let end = ask(&goal("what's open?"), &fake, RunKind::Turn);
    let steps = answer_steps(&end);
    assert_eq!(
        steps.iter().filter(|s| s.starts_with("judged")).count(),
        3,
        "{steps:?}"
    );
    assert_ne!(
        steps.last(),
        Some(&"answer_kept_draft"),
        "a hard draft never ships"
    );
}

/// A follow-up saying a figure only the last turn was given, its record
/// unchanged since: held. Without that turn's line, the same draft is a
/// figure nothing holds.
#[test]
fn a_figure_given_only_last_turn_is_held_while_its_record_is_unchanged() {
    let draft = "\u{201c}team\u{201d} has 58% left of its 5-hour window.";
    let followed = super::Goal {
        thread: Thread {
            given: vec![team_given(42)],
            ..Thread::default()
        },
        ..goal("and how much is left on team?")
    };
    let end = ask(&followed, &Fake::steps(vec![says(draft)]), RunKind::Turn);
    assert_eq!(answer_steps(&end), ["answer"], "{:#?}", end.steps);
    // Bot v3 §3.1 (smart context): a room question's fresh context now
    // seeds the Account's room line itself, so the same figure is held
    // there too; a figure neither turn gives stays hard.
    let fresh = goal("and how much is left on team?");
    let end = ask(&fresh, &Fake::steps(vec![says(draft)]), RunKind::Turn);
    assert_eq!(answer_steps(&end), ["answer"], "{:#?}", end.steps);
    let unheld = "\u{201c}team\u{201d} has 57% left of its 5-hour window.";
    let end = ask(&followed, &Fake::steps(vec![says(unheld)]), RunKind::Turn);
    assert_eq!(answer_steps(&end)[0], "judged_hard", "{:#?}", end.steps);
}

/// A room figure the last turn was given that has changed since: a note
/// (quoting the line as it is now), never held, never the last resort.
#[test]
fn a_room_figure_that_changed_since_gets_the_note() {
    let draft = "\u{201c}team\u{201d} has 70% left of its 5-hour window.";
    let followed = super::Goal {
        thread: Thread {
            given: vec![team_given(30)],
            ..Thread::default()
        },
        ..goal("and how much is left on team?")
    };
    let fake = Fake::steps(vec![says(draft)]);
    let end = ask(&followed, &fake, RunKind::Turn);
    let steps = answer_steps(&end);
    assert_eq!(steps[0], "judged_note", "{:#?}", end.steps);
    assert_eq!(steps.last(), Some(&"answer_kept_draft"));
    // The redraft's note quotes the record's line as it is now.
    let requests = fake.requests.borrow();
    assert!(
        requests[1]
            .prompt
            .contains("58% left of its 5-hour window (42% used)"),
        "{}",
        requests[1].prompt
    );
}

/// §3.6, the reviewer's round-4 case: one note-level sentence never costs
/// the whole answer. Every redraft says it again word for word; the rest
/// holds, so the latest draft with no hard fault ships, never "I couldn't
/// answer that". A style note's one redraft and a note's two alike.
#[test]
fn a_note_said_again_in_every_redraft_never_costs_the_answer() {
    for noted in [
        "There was an error in the arguments.",
        "I'll remember that you check team often.",
    ] {
        let draft = format!("\u{201c}team\u{201d} has 58% left of its 5-hour window. {noted}");
        let followed = super::Goal {
            thread: Thread {
                given: vec![team_given(42)],
                ..Thread::default()
            },
            ..goal("and how much is left on team?")
        };
        let fake = Fake::steps(vec![says(&draft), says(&draft), says(&draft)]);
        let end = ask(&followed, &fake, RunKind::Turn);
        let steps = answer_steps(&end);
        assert_eq!(steps[0], "judged_note", "{noted}: {:#?}", end.steps);
        assert!(!steps.contains(&"judged_hard"), "{noted}: {steps:?}");
        assert_eq!(
            steps.last(),
            Some(&"answer_kept_draft"),
            "{noted}: {steps:?}"
        );
        assert_eq!(shown(&end), draft, "{noted}");
    }
}

/// Live turn 10 (the coordinator, the old pipeline): a draft that passed
/// ended as the bare line. Here a draft that passes ships, whatever was
/// sent back before it.
#[test]
fn a_draft_that_passes_ships_after_a_sent_back_one() {
    let fake = Fake::steps(vec![
        says("I looked that up in smart_context."),
        says("You have 2 sessions."),
    ]);
    let end = ask(&goal("what's open?"), &fake, RunKind::Turn);
    assert_eq!(
        answer_steps(&end),
        ["judged_note", "answer"],
        "{:#?}",
        end.steps
    );
    assert_eq!(shown(&end), "You have 2 sessions.");
}

/// Live turns 4, 6, 8, 9 and 10 (the coordinator): drafts with text, then
/// an empty answer, ended as the bare line. Here the latest draft with
/// only notes ships; an empty answer never wins over a kept draft, and a
/// draft an old check in front refused is never the one kept.
#[test]
fn an_empty_answer_after_noted_drafts_ships_the_latest_noted_one() {
    let fake = Fake::steps(vec![
        says("I looked that up in smart_context."),
        says(
            "I'm not sure what you mean by \u{201c}codex\u{201d} \u{2014} can you clarify which account? You have 2 sessions.",
        ),
        says(""),
    ]);
    let end = ask(&goal("what's open?"), &fake, RunKind::Turn);
    // The second draft is never kept: “codex” is a name no line holds
    // (hard), so the first, noted, is the one kept.
    assert_eq!(
        shown(&end),
        "I looked that up in smart_context.",
        "{:#?}",
        end.steps
    );
    assert_eq!(
        answer_steps(&end).last(),
        Some(&"answer_kept_draft"),
        "{:#?}",
        end.steps
    );
    let fake = Fake::steps(vec![
        says("I looked that up in smart_context."),
        says("Everything is in smart_context."),
        ScriptStep::Text(String::new()),
    ]);
    let end = ask(&goal("what's open?"), &fake, RunKind::Turn);
    assert_eq!(
        shown(&end),
        "Everything is in smart_context.",
        "{:#?}",
        end.steps
    );
}

/// The reviewer's code review, point 5: a kept check's note is sent back
/// once, then the turn settles.
#[test]
fn a_kept_checks_note_costs_one_redraft() {
    let draft = "You have 2 sessions (1).";
    let fake = Fake::steps(vec![says(draft), says(draft), says(draft)]);
    let end = ask(&goal("what's open?"), &fake, RunKind::Turn);
    let steps = answer_steps(&end);
    assert_eq!(steps.first(), Some(&"kept_note"), "{steps:?}");
    assert_eq!(steps.len(), 3, "one draft, one redraft, settled: {steps:?}");
    assert_eq!(steps.last(), Some(&"answer_kept_draft"), "{steps:?}");
    assert_eq!(shown(&end), draft);
}

/// Point 6: between noted drafts, one that answers (a fact a given line
/// holds, or a record cited) wins over a later one that doesn't.
#[test]
fn between_noted_drafts_the_one_that_answers_is_kept() {
    let fake = Fake::steps(vec![
        says("You have 2 sessions (1)."),
        says("I looked that up in smart_context."),
        says(""),
    ]);
    let end = ask(&goal("what's open?"), &fake, RunKind::Turn);
    assert_eq!(
        shown(&end),
        "You have 2 sessions (1).",
        "{:?}",
        answer_steps(&end)
    );
    assert_eq!(answer_steps(&end).last(), Some(&"answer_kept_draft"));
}

/// The coordinator's 60 s bar (2026-12-23): when a redraft starts, the
/// window shows it at once, as a step of the list ("Checking the answer
/// and writing it again"), between the draft sent back and the next
/// generation.
#[test]
fn a_redraft_shows_its_line_as_it_starts() {
    let fake = Fake::steps(vec![
        says("You have 2 sessions (1)."),
        says("You have 2 sessions."),
    ]);
    let end = ask(&goal("what's open?"), &fake, RunKind::Turn);
    let at = end
        .steps
        .iter()
        .position(|s| s.line.key == "redrafting")
        .unwrap_or_else(|| panic!("no redraft line: {:#?}", end.steps));
    let line = &end.steps[at];
    assert_eq!(line.kind, Some(StepKind::Note));
    assert_eq!(end.steps[at - 1].outcome, "kept_note", "{:#?}", end.steps);
    assert_eq!(
        end.steps[at + 1].kind,
        Some(StepKind::Model),
        "{:#?}",
        end.steps
    );
    assert_eq!(
        end.steps
            .iter()
            .filter(|s| s.line.key == "redrafting")
            .count(),
        1
    );
    assert_eq!(shown(&end), "You have 2 sessions.");
}

/// The coordinator (2026-12-23): the wall counts from the send. With a
/// slow smart context (35 s before the first step) and slow steps (7 s
/// each), a turn whose draft was kept ships it at the wall, with no
/// forced step, and ends under the 60 s bar.
#[test]
fn at_the_wall_a_kept_draft_ships_under_sixty_seconds() {
    let mut fake = Fake::steps(vec![
        says("You have 2 sessions (1)."),
        says("You have 2 sessions."),
    ]);
    fake.step_ms = 7_000;
    let end = ask_waited(&goal("what's open?"), &fake, 35_000);
    assert_eq!(shown(&end), "You have 2 sessions (1).", "{:#?}", end.steps);
    assert_eq!(answer_steps(&end).last(), Some(&"answer_kept_draft"));
    assert_eq!(
        fake.calls.get(),
        1,
        "no step after the wall: {:#?}",
        end.steps
    );
    assert!(end.used.ms < 60_000, "{} ms", end.used.ms);
    // With no kept draft, the forced step still ends under the bar.
    let mut fake = Fake::steps(vec![says("\u{201c}codex\u{201d} is out.")]);
    fake.step_ms = 7_000;
    let end = ask_waited(&goal("what's open?"), &fake, 39_000);
    assert!(fake.calls.get() <= 2, "{:#?}", end.steps);
    assert!(end.used.ms < 60_000, "{} ms", end.used.ms);
}

/// The reviewer (2026-12-23): the capability card at the run's start
/// (9 s cold on the last dry run) counts toward the wall too. Here it
/// takes 1.5 s: 32 s waited, the card, then one 7 s step reach the 40 s
/// wall, so the kept draft ships after one step.
#[test]
fn the_runs_own_start_counts_toward_the_wall() {
    let fixture = crate::features::bot::tools::tests::Fixture::new();
    fixture
        .first_world_ms
        .store(1_500, std::sync::atomic::Ordering::Relaxed);
    let mut fake = Fake::steps(vec![
        says("You have 2 sessions (1)."),
        says("You have 2 sessions."),
    ]);
    fake.step_ms = 7_000;
    let end = ask_waited_in(&fixture, &goal("what's open?"), &fake, 32_000);
    assert_eq!(
        fake.calls.get(),
        1,
        "the card's time counted: {:#?}",
        end.steps
    );
    assert_eq!(shown(&end), "You have 2 sessions (1).");
    assert!(end.used.ms >= 40_000, "{} ms", end.used.ms);
}
