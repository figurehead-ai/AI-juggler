//! 0.5.11 (D-200, the Bot gate made reproducible): what the gate pins,
//! one test a source. Two runs of one build gave the model the same
//! request on 76 of 253 cases; the clock (`<now>`, "since 5:33 AM",
//! "resets at 3:31 AM"), SQLite's own clock and ids ending in random bits
//! were the differences, and the waits that give up on a loaded machine
//! could change a turn's path.

use super::{FIXTURES, fixture, pinned_now};
use crate::features::bot::dto::BotLang;
use crate::features::bot::fake::{Fake, ScriptStep};

/// Each fixture's now: as its persona file says it (the fixtures with no
/// clock in their spec on the run's clock).
const NOWS: [(&str, &str, &str); 10] = [
    (
        "maya",
        "Now: Tuesday, 8 December 2026, 1:05 PM",
        "Europe/Lisbon",
    ),
    (
        "devon",
        "Now: Thursday, 10 December 2026, 8:02 AM",
        "America/Chicago",
    ),
    (
        "priya",
        "Now: Wednesday, 9 December 2026, 10:20 AM",
        "America/Toronto",
    ),
    (
        "rosa",
        "Now: Friday, 11 December 2026, 5:45 PM",
        "Europe/Berlin",
    ),
    (
        "sam",
        "Now: Sunday, 13 December 2026, 11:30 AM",
        "America/Los_Angeles",
    ),
    (
        "maintainer",
        "Now: Wednesday, 9 December 2026, 2:30 PM",
        "Europe/London",
    ),
    (
        "gate",
        "Now: Wednesday, 9 December 2026, 2:30 PM",
        "Europe/London",
    ),
    (
        "longrun",
        "Now: Wednesday, 9 December 2026, 2:30 PM",
        "Europe/London",
    ),
    (
        "install",
        "Now: Wednesday, 9 December 2026, 2:30 PM",
        "Europe/London",
    ),
    (
        "install_old",
        "Now: Wednesday, 9 December 2026, 2:30 PM",
        "Europe/London",
    ),
];

/// The wall clock: every fixture is built and asked on its persona's own
/// "Now" and zone, whatever the hour the gate runs at, and the clock
/// stays inside that minute while the fixture is built.
#[test]
fn each_fixture_runs_on_its_personas_clock_and_zone() {
    assert_eq!(
        NOWS.map(|(name, _, _)| name),
        FIXTURES,
        "a clock for every fixture"
    );
    for (name, now, zone) in NOWS {
        let fx = fixture(name).unwrap();
        assert_eq!(fx.now, pinned_now(fx.spec_now).0, "{name}");
        let read = crate::commands::now_millis();
        assert!(
            read > fx.now && read - fx.now < 60_000,
            "{name}: {}",
            read - fx.now
        );
        let lines = crate::features::bot::environment::Environment::gather(&fx.state, read)
            .now_lines(BotLang::En);
        assert!(lines.starts_with(now), "{name}: {lines}");
        assert!(
            lines.contains(&format!("Time zone: {zone}")),
            "{name}: {lines}"
        );
        assert_eq!(
            crate::features::schedule::zone::local().iana_name(),
            Some(zone),
            "{name}"
        );
        drop(fx);
        // Dropped, the wall clock is back.
        assert!(crate::commands::now_millis() > 1_765_800_000_000, "{name}");
    }
}

/// One question on a fresh fixture, through Bot's loop on a fake model;
/// the requests it sent.
fn requests(persona: &str, screen: &super::bank::Screen, question: &str) -> Vec<String> {
    let fx = fixture(persona).unwrap();
    let model = Fake::steps(vec![ScriptStep::answer(&[("Here it is.", &[])], true)]);
    let mut input = crate::features::bot::real_model_tests::input(question, None);
    input.here = Some(super::here_of(&fx, screen));
    crate::features::bot::commands::bot_new_topic_impl(&fx.state).unwrap();
    let _ = crate::features::bot::commands::bot_ask_with(&fx.state, &input, &model).unwrap();
    model
        .requests
        .borrow()
        .iter()
        .map(|r| format!("{}\n{}", r.instructions, r.prompt))
        .collect()
}

/// The whole of it: the same question on two fresh fixtures sends the
/// same request, byte for byte. The gate's cases where runs differed:
/// `<now>` and every clock time; the long-running fixture's memories told
/// "just now" (written in one millisecond: their order came from random
/// ids); and its project pools, which SQLite stamped with its own clock in
/// whole seconds ("all changed at 4:53 AM" in one run, "the newest is
/// infra" in the next).
#[test]
fn the_same_question_on_two_fresh_fixtures_sends_the_same_request() {
    use super::bank::Screen;
    for (persona, screen, question) in [
        (
            "maya",
            Screen::Named("Accounts".to_owned()),
            "how much room on work max",
        ),
        ("maya", Screen::Bot, "How often do you create Bot reports?"),
        (
            "longrun",
            Screen::Bot,
            "How many accounts are there in total?",
        ),
        ("longrun", Screen::Bot, "How many pools?"),
    ] {
        let first = requests(persona, &screen, question);
        let second = requests(persona, &screen, question);
        assert!(!first.is_empty(), "{persona}: {question}");
        assert!(
            first.iter().any(|r| r.contains("<now>")),
            "{persona}: {question}"
        );
        assert_eq!(first, second, "{persona}: {question}");
    }
}

/// The waits that give up on a loaded machine: on a pinned clock a turn's
/// wall budget, a tool's time-out and an embedding's wait last at least
/// [`juggler_core::clock::PINNED_WAIT`]; unpinned, as shipped.
#[test]
fn a_pinned_turn_waits_for_the_machine() {
    use crate::features::bot::agent::budget::{Budget, RunKind};
    let turn = Budget::of(RunKind::Turn);
    assert_eq!(turn.held(), turn, "unpinned: the row as shipped");
    let fx = fixture("maya").unwrap();
    let held = turn.held();
    assert!(
        u128::from(held.wall_ms) >= juggler_core::clock::PINNED_WAIT.as_millis(),
        "{held:?}"
    );
    assert_eq!(
        Budget {
            wall_ms: turn.wall_ms,
            gather_ms: turn.gather_ms,
            bar_ms: turn.bar_ms,
            ..held
        },
        turn
    );
    drop(fx);
    assert_eq!(turn.held(), turn);
}
