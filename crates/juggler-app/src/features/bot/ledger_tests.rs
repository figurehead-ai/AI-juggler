//! AJ-E3819 R1 and R4: the ledger (ADR-0037 §5.4) as the context core's
//! `conversation` section.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use juggler_core::storage::memory::Turn;

use super::{ASKED_LINES, lines};
use crate::features::ai::context::{BOT_STEP, Piece, assemble};
use crate::features::bot::dto::{BotRowKind, BotState};
use crate::features::bot::world::empty_row;
use crate::features::bot::world::tests_support::kept_turn as turn;

/// A row of `kind` named `title`, in `state`.
fn row(kind: BotRowKind, title: &str, state: BotState) -> crate::features::bot::dto::BotRowInfo {
    let mut row = empty_row(kind, format!("id-{title}"), title.to_owned());
    row.state = Some(state);
    row
}

/// The words a line says outside its quoted spans (the user's question
/// and the records' names are theirs).
fn unquoted(line: &str) -> Vec<String> {
    let outside: String = line
        .split(['\u{201c}', '\u{201d}'])
        .step_by(2)
        .collect::<Vec<_>>()
        .join(" ");
    crate::features::bot::check::words(&outside)
}

/// The topic's turns, newest first: what the user asked, what it found,
/// and answers full of state words that must never reach the ledger.
fn topic() -> Vec<Turn> {
    vec![
        turn(
            0,
            "is it done yet?",
            "answered",
            &[row(BotRowKind::Session, "web", BotState::Finished)],
            "Yes: web finished 2 minutes ago qzxanswercanary.",
        ),
        turn(
            1,
            "is web stuck?",
            "answered",
            &[row(BotRowKind::Session, "web", BotState::Stuck)],
            "web is stuck: no output for 20 minutes.",
        ),
        turn(
            2,
            "what needs me",
            "answered",
            &[
                row(BotRowKind::Session, "api", BotState::AsksYou),
                row(BotRowKind::Task, "Sign the build", BotState::Blocked),
                row(
                    BotRowKind::Task,
                    "Write the release notes",
                    BotState::Blocked,
                ),
            ],
            "api waits for you; two tasks are blocked.",
        ),
        turn(
            3,
            "Remember: call api the payments agent",
            "remembered",
            &[],
            "",
        ),
        turn(4, "what is 3+5", "general", &[], "8"),
        turn(5, "flurble wibbit?", "dont_know", &[], ""),
    ]
}

/// ADR-0037 §10.1's `the_ledger_holds_no_state_words`: whatever the
/// earlier answers said and whatever state their records were in, the
/// ledger holds the user's questions, the records' kinds and names and
/// what came of each turn by kind and count; never a state, never an
/// answer's words.
#[test]
fn the_ledger_holds_no_state_words() {
    const STATES: [&str; 14] = [
        "finished", "stuck", "working", "waiting", "waits", "blocked", "failed", "done", "ended",
        "running", "ready", "asks", "idle", "paused",
    ];
    let ledger = lines(&topic());
    assert!(!ledger.is_empty());
    for line in &ledger {
        assert!(
            !line.contains("qzxanswercanary"),
            "an answer's words: {line}"
        );
        for word in unquoted(line) {
            assert!(!STATES.contains(&word.as_str()), "{word:?} in {line}");
        }
    }
    // Newest first: the subjects, then the questions as asked.
    assert_eq!(
        ledger[0],
        "Records in play: \u{201c}web\u{201d} (session) \u{00b7} \u{201c}api\u{201d} (session) \u{00b7} \u{201c}Sign the build\u{201d} (task) \u{00b7} \u{201c}Write the release notes\u{201d} (task)"
    );
    assert_eq!(
        ledger[1],
        "Asked \u{201c}is it done yet?\u{201d} \u{00b7} found 1 session"
    );
    assert_eq!(
        ledger[3],
        "Asked \u{201c}what needs me\u{201d} \u{00b7} found 1 session, 2 tasks"
    );
    assert!(ledger[4].ends_with("set in this conversation: a memory kept"));
    assert!(ledger[5].ends_with("a general answer, no records"));
    assert!(ledger[6].ends_with("found nothing"));
}

/// Older turns fold into one counted line; a long question keeps its
/// first twenty words; a forgotten (redacted) turn leaves the ledger at
/// once, its question and its records with it.
#[test]
fn older_turns_fold_and_a_forgotten_turn_leaves() {
    let long = (0..30)
        .map(|i| format!("w{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut turns: Vec<Turn> = (0..9)
        .map(|n| turn(n, &format!("question {n}"), "dont_know", &[], ""))
        .collect();
    turns[0].question = long;
    let ledger = lines(&turns);
    assert_eq!(ledger.len(), ASKED_LINES + 1);
    assert!(ledger[0].contains("w19\u{2026}") && !ledger[0].contains("w20"));
    assert_eq!(ledger.last().unwrap(), "and 3 earlier questions");

    let mut topic = topic();
    topic[1].redacted = true;
    topic[1].question = String::new();
    let ledger = lines(&topic);
    assert!(!ledger.iter().any(|l| l.contains("is web stuck")));
    topic[0].redacted = true;
    let ledger = lines(&topic);
    assert!(
        !ledger[0].contains("web"),
        "a forgotten turn's records leave with it: {}",
        ledger[0]
    );
}

/// AJ-E3819 R4: the ledger fits the `conversation` share of every
/// `BotStep` row: placed through the one assembler, the section never
/// passes its share, and on an ordinary topic the newest question before
/// the thread's recent ones is always placed.
#[test]
fn the_ledger_fits_its_share_in_every_row() {
    let mut long_topic = topic();
    for n in 6..12 {
        long_topic.push(turn(
            n,
            &"a long earlier question about the release and its build ".repeat(8),
            "answered",
            &[row(
                BotRowKind::Pool,
                &format!("pool number {n}"),
                BotState::Ready,
            )],
            "",
        ));
    }
    // 0.5.7: the conversation section holds the turns before the thread's
    // recent ones (those go whole, with their answers, in `thread`), and
    // the records talked about are the thread's.
    for turns in [topic(), long_topic] {
        let ledger = super::older(&turns, crate::features::bot::talked::RECENT);
        for row in &BOT_STEP {
            let piece = Piece {
                section: "conversation",
                heading: Some("Earlier in this conversation:".to_owned()),
                items: ledger.clone(),
                ..Piece::default()
            };
            let out = assemble(row, &[piece]).unwrap();
            let share = row.share("conversation").unwrap().tokens;
            let text = out.section("conversation").unwrap();
            assert!(
                crate::features::ai::run::estimate(text) <= share,
                "{} > {share} at {}",
                crate::features::ai::run::estimate(text),
                row.window
            );
            assert!(!text.contains("Records in play"), "{}: {text}", row.window);
            assert!(!text.contains("is it done yet?"), "a recent turn: {text}");
            // The thread carries the last three; the newest before them is
            // the ledger's first.
            assert!(!text.contains("what needs me"), "a recent turn: {text}");
            assert!(
                text.contains("call api the payments agent"),
                "{}: {text}",
                row.window
            );
        }
    }
}

/// AJ-E3819 R5 (ADR-0037 §10.1's `a_remembered_answer_never_contradicts_live_facts`):
/// a kept turn read back shows each record as it stands now: a changed
/// one with its state *then* beside it, an unchanged one once, a removed
/// one "no longer here", and a forgotten memory gone; nothing of then is
/// shown as now.
#[test]
fn a_remembered_answer_never_contradicts_live_facts() {
    use crate::features::bot::world::tests_support::row as live;
    let kept = turn(
        0,
        "what needs me",
        "answered",
        &[
            live(BotRowKind::Session, "web", Some(BotState::Stuck)),
            live(BotRowKind::Session, "api", Some(BotState::AsksYou)),
            live(BotRowKind::Session, "docs", Some(BotState::Working)),
            empty_row(BotRowKind::Memory, "m1".into(), String::new()),
        ],
        "",
    );
    let world = crate::features::bot::world::World {
        sessions: vec![
            live(BotRowKind::Session, "web", Some(BotState::Finished)),
            live(BotRowKind::Session, "api", Some(BotState::AsksYou)),
        ],
        ..crate::features::bot::world::World::default()
    };
    let info = crate::features::bot::history::turn_info(&kept, Some(&world), &|_| None);
    let by = |id: &str| info.rows.iter().find(|r| r.id == id).unwrap();
    assert_eq!(by("web").state, Some(BotState::Finished), "now");
    assert_eq!(
        by("web").then_state,
        Some(BotState::Stuck),
        "then, beside it"
    );
    assert_eq!(by("api").state, Some(BotState::AsksYou));
    assert_eq!(by("api").then_state, None, "unchanged: said once");
    assert!(by("docs").gone, "removed: no longer here");
    assert!(by("m1").gone, "a forgotten memory reads as gone");
}

/// 0.5.10: the questions the history and the ledger give are the newest
/// kept turns, `recent` whole and then the "Asked" lines; a redacted turn
/// isn't one, and older turns are left to the smart context.
#[test]
fn the_covered_questions_are_the_history_and_the_asked_lines() {
    let turns: Vec<Turn> = (0..12)
        .map(|n| Turn {
            redacted: n == 1,
            ..turn(n, &format!("q{n}"), "answered", &[], "")
        })
        .collect();
    let covered = super::covered(&turns, 3);
    assert_eq!(covered.len(), 3 + ASKED_LINES);
    assert_eq!(covered.first().map(String::as_str), Some("q0"));
    assert!(!covered.contains(&"q1".to_owned()));
    assert!(!covered.contains(&"q11".to_owned()));
}
