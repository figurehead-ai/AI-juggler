//! The coordinator's usage claims (2026-12-23, the usage check's job
//! under the tiers): an Account's state, share and reset said against
//! its own record, never against `account_usage`'s wording. Invented
//! names; the fixture's Accounts with their windows set per case.

#![allow(clippy::panic, reason = "a test: a failed step fails the test")]

use std::sync::Arc;

use super::budget::RunKind;
use super::tests::{ask_in, goal};
use super::{Outcome, RunEnd};
use crate::features::bot::dto::BotWindow;
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::bot::tools::tests::{Fixture, NOW, world};

const MIN: i64 = 60_000;

/// The zone the expected reset words are written in, pinned for this
/// thread: `NOW` is 7:00 AM in America/New_York (noon in UTC, where CI
/// runs), so "today at 8:30 AM" and "tonight" hold on every machine.
fn in_eastern_time() -> juggler_core::clock::Pinned {
    juggler_core::clock::pin(NOW, Some("America/New_York"))
}

/// The fixture with “work” `used`% used of its 5-hour window, resetting
/// `reset_min` minutes from now, and its weekly window `weekly`% used
/// when given.
fn work(used: u32, reset_min: i64, weekly: Option<u32>) -> Fixture {
    account("work", used, reset_min, weekly)
}

/// As [`work`], of the Account `id`.
fn account(id: &str, used: u32, reset_min: i64, weekly: Option<u32>) -> Fixture {
    let mut w = world();
    let a = w.accounts.iter_mut().find(|a| a.id == id).unwrap();
    a.used_percent = Some(used);
    a.resets_at_ms = Some(NOW + reset_min * MIN);
    a.windows = vec![BotWindow {
        window: "five_hour",
        used_percent: used,
        resets_at_ms: Some(NOW + reset_min * MIN),
    }];
    if let Some(weekly) = weekly {
        a.windows.push(BotWindow {
            window: "weekly",
            used_percent: weekly,
            resets_at_ms: Some(NOW + 3 * 24 * 60 * MIN),
        });
    }
    Fixture {
        world: Arc::new(w),
        ..Fixture::new()
    }
}

fn says(text: &str) -> ScriptStep {
    ScriptStep::answer(&[(text, &[])], false)
}

/// The answer steps' outcomes, the words shown, and the first send-back's
/// prompt (empty when none).
fn told(fx: &Fixture, question: &str, draft: &str) -> (Vec<String>, String, String) {
    let fake = Fake::steps(vec![says(draft), says(draft), says(draft)]);
    let end: RunEnd = ask_in(fx, &goal(question), &fake, RunKind::Turn, true);
    let steps = end
        .steps
        .iter()
        .filter(|s| s.kind == Some(super::StepKind::Answer))
        .map(|s| s.outcome.clone())
        .collect();
    let shown = match &end.outcome {
        Outcome::Answered(c) => c
            .parts
            .iter()
            .map(|p| p.text.clone())
            .collect::<Vec<_>>()
            .join(" "),
        other => format!("{other:?}"),
    };
    let back = fake
        .requests
        .borrow()
        .get(1)
        .map(|r| r.prompt.clone())
        .unwrap_or_default();
    (steps, shown, back)
}

const Q: &str = "is \u{201c}work\u{201d} out of usage?";

/// Ships as written, sent back never.
fn ships(fx: &Fixture, question: &str, draft: &str) {
    let (steps, shown, back) = told(fx, question, draft);
    // The send-back's note ends it (before the draft and the context).
    let note = back
        .char_indices()
        .rev()
        .nth(900)
        .map_or(back.as_str(), |(at, _)| &back[at..]);
    assert_eq!(steps, ["answer"], "{draft}: {note}");
    assert_eq!(shown, draft);
}

/// Sent back for `outcome` every time, the note saying `note`; never
/// shown.
fn refused(fx: &Fixture, question: &str, draft: &str, outcome: &str, note: &str) {
    let (steps, shown, back) = told(fx, question, draft);
    assert_eq!(steps[0], outcome, "{draft}: {steps:?}");
    assert_ne!(shown, draft);
    assert!(back.contains(note), "{draft}: {back}");
}

#[test]
fn out_of_usage_said_with_room_left_is_refused_with_the_share_left() {
    refused(
        &work(60, 90, None),
        Q,
        "\u{201c}work\u{201d} is out of usage.",
        "usage_state",
        "\u{201c}work\u{201d} has 40% of its five-hour window left, so it isn't out.",
    );
    // A window named that has room: out of it is false too.
    refused(
        &work(100, 90, Some(30)),
        Q,
        "\u{201c}work\u{201d} is out of its weekly window.",
        "usage_state",
        "\u{201c}work\u{201d} has 70% of its weekly window left, so it isn't out.",
    );
}

#[test]
fn a_reset_said_on_another_day_is_hard_and_quotes_its_own_line() {
    let _zone = in_eastern_time();
    refused(
        &work(60, 90, None),
        "when does \u{201c}work\u{201d} reset?",
        "\u{201c}work\u{201d} resets tomorrow at 8:30 AM.",
        "judged_hard",
        "the time is given for another day: \u{201c}- \u{201c}work\u{201d} has room: 40% of its five-hour window is left, 60% used, and it resets today at 8:30 AM.",
    );
}

#[test]
fn usage_left_said_at_its_limit_is_refused_with_the_limit() {
    refused(
        &work(100, 90, None),
        "does \u{201c}work\u{201d} have usage left?",
        "\u{201c}work\u{201d} has usage left.",
        "usage_state",
        "\u{201c}work\u{201d} is at its limit: 0% of its five-hour window is left.",
    );
    // Row 8 (room claimed on a full window) holds "plenty left".
    refused(
        &account("team", 100, 90, None),
        "does \u{201c}team\u{201d} have usage left?",
        "\u{201c}team\u{201d} has plenty left.",
        "room",
        "",
    );
}

#[test]
fn a_return_at_another_clock_is_hard_and_quotes_the_reset() {
    let _zone = in_eastern_time();
    refused(
        &work(100, 90, None),
        "when is \u{201c}work\u{201d} back?",
        "\u{201c}work\u{201d} is back at 3 PM.",
        "judged_hard",
        "says \u{201c}3 PM\u{201d}, but nothing you were given holds it; the line given of the same subject says: \u{201c}- \u{201c}work\u{201d} is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 8:30 AM.",
    );
}

#[test]
fn true_usage_answers_ship_as_written() {
    let _zone = in_eastern_time();
    // "Almost out" at 3% left.
    ships(
        &work(97, 90, None),
        "how much is left on \u{201c}work\u{201d}?",
        "\u{201c}work\u{201d} is almost out: 3% of its 5-hour window is left.",
    );
    // "Tonight" and "in about 13 hours" for the same reset (8:00 PM, 13
    // hours after 7:00 AM).
    for draft in [
        "\u{201c}work\u{201d} resets tonight.",
        "\u{201c}work\u{201d} resets in about 13 hours.",
        "\u{201c}work\u{201d} resets in about thirteen hours.",
    ] {
        ships(
            &work(60, 13 * 60, None),
            "when does \u{201c}work\u{201d} reset?",
            draft,
        );
    }
    // Out of the 5-hour window, the weekly one with room, the window named.
    for draft in [
        "\u{201c}work\u{201d} is out of its 5-hour window, but its weekly window isn't used up.",
        "\u{201c}work\u{201d} is out of its five-hour window. Its weekly window still has room.",
    ] {
        ships(&work(100, 90, Some(30)), Q, draft);
    }
    // Out, the 5-hour window used up and no window named: the user can't
    // work in it now.
    ships(
        &work(100, 90, Some(30)),
        Q,
        "\u{201c}work\u{201d} is out of usage.",
    );
    // The reviewer's ruling 2: so is out with the weekly window used up
    // and the 5-hour one not.
    ships(
        &work(40, 90, Some(100)),
        Q,
        "\u{201c}work\u{201d} is out of usage.",
    );
}

/// The handle the first request's context gives the Account `title`.
fn handle_in(prompt: &str, title: &str) -> String {
    prompt
        .lines()
        .find(|l| l.contains(&format!("\u{201c}{title}\u{201d}")) && l.contains("[r"))
        .and_then(|l| l.rsplit_once("[r"))
        .map(|(_, h)| format!("r{}", h.trim_end_matches(']')))
        .unwrap()
}

/// A model citing, on every draft, the handle its context gave `cited`.
fn citing(text: &'static str, cited: &'static str) -> Fake {
    Fake::stepping(Box::new(move |request| {
        let handle = handle_in(&request.prompt, cited);
        ScriptStep::answer(&[(text, &[handle.as_str()])], true)
            .draft()
            .map(|d| d.text)
    }))
}

/// The reviewer's rows ruling (2026-12-23): the words name the record, so
/// the link follows the words, and the facts are read of the named one.
#[test]
fn a_sentence_naming_one_account_while_citing_another_is_checked_and_linked_by_its_name() {
    // A false "out" of “work”, cited to “team”, which is out: refused
    // against “work”'s own facts.
    let fx = {
        let mut w = world();
        for (id, used) in [("work", 60), ("team", 100)] {
            let a = w.accounts.iter_mut().find(|a| a.id == id).unwrap();
            a.used_percent = Some(used);
            a.windows[0].used_percent = used;
        }
        Fixture {
            world: Arc::new(w),
            ..Fixture::new()
        }
    };
    let fake = citing("\u{201c}work\u{201d} is out of usage.", "team");
    let end = ask_in(&fx, &goal(Q), &fake, RunKind::Turn, true);
    assert_eq!(
        end.steps
            .iter()
            .find(|s| s.kind == Some(super::StepKind::Answer))
            .unwrap()
            .outcome,
        "usage_state"
    );
    assert!(
        fake.requests.borrow()[1].prompt.contains(
            "\u{201c}work\u{201d} has 40% of its five-hour window left, so it isn't out."
        ),
        "{}",
        fake.requests.borrow()[1].prompt
    );
    // A true one, cited to “team”: shipped, linked to “work”.
    let fx = work(100, 90, None);
    let fake = citing("\u{201c}work\u{201d} is out of usage.", "team");
    assert_eq!(linked_rows(&fx, &fake), ["work"]);
    // Naming both, it keeps its citation.
    let fake = citing(
        "\u{201c}work\u{201d} is out of usage, so use \u{201c}team\u{201d}.",
        "team",
    );
    assert_eq!(linked_rows(&fx, &fake), ["team"]);
}

/// The titles of the rows a turn on `fx` asking [`Q`] links, its draft
/// `fake`'s.
fn linked_rows(fx: &Fixture, fake: &Fake) -> Vec<String> {
    let end = ask_in(fx, &goal(Q), fake, RunKind::Turn, true);
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?}", end.outcome);
    };
    checked.rows.iter().map(|r| r.title.clone()).collect()
}

/// The reviewer's code review (2026-12-23), point 1: the past is no state
/// now. Complaint row 78's own answer ("last hit its limit on Monday")
/// ships while the Account has room.
#[test]
fn a_limit_hit_in_the_past_is_no_state_now() {
    // Each is read by the tiers too (an unheld clock or count is hard
    // there); here only that the state check leaves it alone.
    for draft in [
        "\u{201c}work\u{201d} last hit its limit on Monday at 3:10 PM.",
        "\u{201c}work\u{201d} ran out twice this week.",
        "\u{201c}work\u{201d} reached its limit 4 times.",
    ] {
        let (steps, _, _) = told(
            &work(60, 90, None),
            "how often does \u{201c}work\u{201d} run out?",
            draft,
        );
        assert!(
            !steps.iter().any(|s| s == "usage_state"),
            "{draft}: {steps:?}"
        );
    }
}

/// Point 2: a condition or the future is no state now; German "hat noch"
/// speaks of usage only with its noun.
#[test]
fn a_condition_or_the_future_is_no_state_now() {
    for used in [10, 100] {
        ships(
            &work(used, 90, None),
            Q,
            "If \u{201c}work\u{201d} is out, wait until it resets.",
        );
        ships(
            &work(used, 90, None),
            Q,
            "\u{201c}work\u{201d} will have usage left once it resets.",
        );
        // The re-review, point 5: a curly apostrophe too.
        ships(
            &work(used, 90, None),
            Q,
            "The \u{201c}work\u{201d} account\u{2019}ll have usage left once it resets.",
        );
    }
    let (steps, _, _) = told(
        &work(100, 90, None),
        "hat \u{201e}work\u{201c} noch Sitzungen?",
        "\u{201e}work\u{201c} hat noch zwei Sitzungen.",
    );
    assert!(!steps.iter().any(|s| s == "usage_state"), "{steps:?}");
}

/// Point 3: a window whose reset has passed is unknown: neither "out" nor
/// "usage left" is held to its old share.
#[test]
fn a_window_whose_reset_has_passed_is_unknown() {
    for draft in [
        "\u{201c}work\u{201d} has usage left.",
        "\u{201c}work\u{201d} is out of usage.",
    ] {
        let (steps, _, _) = told(&work(100, -10, None), Q, draft);
        assert!(
            !steps.iter().any(|s| s == "usage_state"),
            "{draft}: {steps:?}"
        );
    }
}

/// Point 4: a comparison cites both Accounts; a citation moves only when
/// the record named isn't cited already.
#[test]
fn a_comparison_keeps_both_citations() {
    let fx = work(10, 90, None);
    let fake = Fake::stepping(Box::new(move |request| {
        let (w, t) = (
            handle_in(&request.prompt, "work"),
            handle_in(&request.prompt, "team"),
        );
        ScriptStep::answer(
            &[(
                "\u{201c}work\u{201d} has the most left.",
                &[w.as_str(), t.as_str()],
            )],
            true,
        )
        .draft()
        .map(|d| d.text)
    }));
    let end = ask_in(
        &fx,
        &goal("which has the most left?"),
        &fake,
        RunKind::Turn,
        true,
    );
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?} {:#?}", end.outcome, end.steps);
    };
    let mut titles: Vec<&str> = checked.rows.iter().map(|r| r.title.as_str()).collect();
    titles.sort_unstable();
    assert_eq!(titles, ["team", "work"]);
}
