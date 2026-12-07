//! 0.5.7: the thread a follow-up carries (the coordinator's ruling on
//! follow-ups): the last exchanges with what Bot said, the records talked
//! about as they are now, and the others of a small kind.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use juggler_core::storage::memory::Turn;

use super::{RECENT, thread};
use crate::features::bot::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::bot::world::World;
use crate::features::bot::world::tests_support::{account, row};

/// A kept turn, newest first by `n`: its question, the rows it cited and
/// the words it showed.
fn turn(n: usize, question: &str, rows: &[BotRowInfo], shown: &str) -> Turn {
    Turn {
        id: format!("t{n}"),
        topic: "topic-1".into(),
        at_ms: 1_800_000_000_000 - i64::try_from(n).unwrap() * 60_000,
        question: question.into(),
        outcome: if rows.is_empty() {
            "general"
        } else {
            "answered"
        }
        .into(),
        shown: Some(shown.into()),
        cites: crate::features::bot::history::cites_json(rows),
        entities: "{}".into(),
        has_agent_words: false,
        redacted: false,
    }
}

/// Maya's records now: three Accounts, a session at its limit, one asking.
fn world() -> World {
    World {
        accounts: vec![
            account("Work Max", 96),
            account("Personal Max", 22),
            account("ChatGPT Plus", 10),
        ],
        sessions: vec![
            row(
                BotRowKind::Session,
                "billing-migration",
                Some(BotState::Limit),
            ),
            row(
                BotRowKind::Session,
                "checkout-tests",
                Some(BotState::AsksYou),
            ),
            row(BotRowKind::Session, "shop", Some(BotState::Finished)),
            row(BotRowKind::Session, "shop", Some(BotState::Finished)),
        ],
        ..World::default()
    }
}

fn names(rows: &[BotRowInfo]) -> Vec<&str> {
    rows.iter().map(|r| r.title.as_str()).collect()
}

/// "how long" and "and the other one?" have their thread: the last
/// exchanges with what was said, oldest first; the records the newest
/// answer named first, in the order it named them, then the turn before's;
/// and the other Accounts, for "the other one".
#[test]
fn a_follow_up_carries_the_last_exchanges_and_what_they_talked_about() {
    let w = world();
    let turns = vec![
        // Newest: a plain reply that cites nothing still names its records.
        turn(
            0,
            "how long",
            &[],
            "Work Max resets at 5:00 AM, so billing-migration can go on in about two hours.",
        ),
        turn(
            1,
            "work just died",
            &[w.sessions[0].clone()],
            "billing-migration stopped: Work Max reached its limit.",
        ),
        turn(
            2,
            "what needs me",
            &[w.sessions[1].clone()],
            "checkout-tests asks you.",
        ),
    ];
    let t = thread(&turns, Some(&w));
    assert_eq!(t.recent.len(), RECENT);
    // The control run: the last three, oldest first.
    assert_eq!(t.recent[0].0, "what needs me", "oldest first");
    assert_eq!(t.recent[1].0, "work just died");
    assert_eq!(t.recent[2].0, "how long");
    assert!(t.recent[2].1.starts_with("Work Max resets at 5:00 AM"));
    assert_eq!(
        names(&t.talked),
        ["Work Max", "billing-migration", "checkout-tests"],
        "newest turn first, each in the order its answer said them"
    );
    assert_eq!(
        t.talked[1].state,
        Some(BotState::Limit),
        "read again from the records now"
    );
    assert_eq!(names(&t.others), ["Personal Max", "ChatGPT Plus"]);
}

/// A state of then never passes as now: a cited record the records no
/// longer hold keeps only its kind and name; a name several records share
/// ("shop") names none of them; a forgotten turn leaves at once.
#[test]
fn what_was_said_then_never_passes_as_now() {
    let w = world();
    let mut gone = row(BotRowKind::Session, "old-spike", Some(BotState::Working));
    gone.at_ms = Some(1);
    let mut turns = vec![
        turn(
            0,
            "and shop?",
            &[gone],
            "old-spike is working; shop is done.",
        ),
        turn(
            1,
            "is the stripe one done",
            &[],
            "No, checkout-tests asks you.",
        ),
    ];
    let t = thread(&turns, Some(&w));
    let old = t.talked.iter().find(|r| r.title == "old-spike").unwrap();
    assert_eq!(old.state, None);
    assert_eq!(old.at_ms, None);
    assert!(!names(&t.talked).contains(&"shop"));
    turns[0].redacted = true;
    let t = thread(&turns, Some(&w));
    assert_eq!(t.recent.len(), 1);
    assert_eq!(names(&t.talked), ["checkout-tests"]);
}

/// A long answer is cut to its first words; no world, no others.
#[test]
fn a_long_answer_is_cut_and_no_world_reads_no_others() {
    let long = "word ".repeat(80);
    let t = thread(&[turn(0, "tell me everything", &[], &long)], None);
    assert!(t.recent[0].1.ends_with('\u{2026}'));
    assert!(t.recent[0].1.split_whitespace().count() <= 46);
    assert!(t.others.is_empty());
}

/// The bank's S-C5 ("is this one done" on rsvp-form, then "and the other
/// one"): of a large kind, the others are the few open or needing the
/// user, not every finished session.
#[test]
fn of_a_large_kind_the_others_are_the_ones_in_play() {
    let mut sessions: Vec<BotRowInfo> = (0..8)
        .map(|n| {
            row(
                BotRowKind::Session,
                &format!("done-{n}"),
                Some(BotState::Finished),
            )
        })
        .collect();
    sessions.push(row(BotRowKind::Session, "rsvp-form", Some(BotState::Limit)));
    sessions.push(row(
        BotRowKind::Session,
        "login-with-google",
        Some(BotState::AsksYou),
    ));
    let w = World {
        sessions,
        ..World::default()
    };
    let rsvp = w.sessions[8].clone();
    let t = thread(
        &[turn(
            0,
            "is this one done",
            &[rsvp],
            "No, rsvp-form reached its limit.",
        )],
        Some(&w),
    );
    assert_eq!(names(&t.talked), ["rsvp-form"]);
    assert_eq!(names(&t.others), ["login-with-google"]);
}
