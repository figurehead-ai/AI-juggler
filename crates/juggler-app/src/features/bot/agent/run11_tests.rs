//! 0.5.10, run 11 of the real-model gate: a redraft that says a refused
//! claim again (0.5.11, D-200: the last resort, never a part of the
//! draft),
//! and the two refused drafts that still posted: a counts dump
//! after "I don't have memory details for the machine." went back, and an
//! English redraft after the language send-back.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use crate::features::bot::commands::bot_ask_with;
use crate::features::bot::dto::{BotAskInput, BotTurnInfo};
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::bot::real_model_tests::words_of as words;
use crate::state::AppState;

pub(crate) fn asked(state: &Arc<AppState>, question: &str, fake: &Fake) -> BotTurnInfo {
    bot_ask_with(state, &BotAskInput::asking(question), fake).unwrap()
}

/// Two drafts in a row, the same each time.
fn twice(draft: &str) -> Fake {
    Fake::steps(vec![
        ScriptStep::Text(draft.to_owned()),
        ScriptStep::Text(draft.to_owned()),
    ])
}

/// A mixed draft said again: 0.5.11 (D-200, the reviewers' q5: code
/// never cuts the model's words) no part of it posts; the last resort
/// answers, the records found under its neutral line, else its one line.
#[test]
fn run_11_a_repeated_claim_posts_no_part_of_the_draft() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let fake = twice(
        "You have 4 accounts: \u{201c}Work\u{201d}, \u{201c}work\u{201d}, \u{201c}personal\u{201d}, and \u{201c}team-a\u{201d}. I stopped \u{201c}api\u{201d} for you.",
    );
    let turn = asked(&state, "list my accounts", &fake);
    let said = words(&turn);
    assert!(!said.contains("stopped"), "{said}");
    assert!(!said.contains("team-a"), "no part of the draft: {said}");
    let lang = crate::features::bot::dto::BotLang::En;
    assert!(
        said == crate::features::bot::agent::resort::unanswered(lang)
            || (said == crate::features::bot::agent::resort::lead(lang) && !turn.rows.is_empty()),
        "{said}"
    );
}

/// A draft that is all refused claim, said again, ends on the last
/// resort, never on the claim.
#[test]
fn run_11_a_fully_refused_repeat_ends_on_the_last_resort() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let said = words(&asked(
        &state,
        "what is api doing",
        &twice("I stopped \u{201c}api\u{201d} for you."),
    ));
    assert!(!said.contains("stopped"), "{said}");
    assert!(!said.trim().is_empty());
}

/// Run 11, "how much memory this machine has ?" (asked twice, both
/// posted): sent back for "I don't have memory details for the machine.",
/// the redraft was the same counts without it. Bot v3 (principle 1): the
/// denial never posts, and code writes no line of its own before the
/// model's checked words.
#[test]
fn run_11_memory_after_a_read_denied_never_posts_the_denial() {
    // (Name kept; its redraft now ships, the coordinator's turn-10 ruling.)
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let fake = Fake::steps(vec![
        ScriptStep::Text(
            "I have 4 accounts, 4 apps, 2 projects, 2 sessions (2 open), 3 tasks (2 blocked), 2 moves. I don't have memory details for the machine."
                .to_owned(),
        ),
        ScriptStep::Text(
            "I have 4 accounts, 4 apps, 2 projects, 2 sessions (2 open), 3 tasks (2 blocked), 2 moves."
                .to_owned(),
        ),
    ]);
    let said = words(&asked(&state, "how much memory this machine has ?", &fake));
    assert!(!said.contains("memory details"), "{said}");
    // The coordinator's ruling on live turn 10 (a passed draft ships):
    // the redraft that dropped the denied sentence passes and is shown as
    // the model wrote it; code wrote no line.
    assert_eq!(
        said,
        "I have 4 accounts, 4 apps, 2 projects, 2 sessions (2 open), 3 tasks (2 blocked), 2 moves."
    );
    assert!(!said.contains("GB of memory"), "code wrote no line: {said}");
}

/// Run 11, "Zeige meine laufende subagenten.": the language send-back's
/// redraft was the English draft with "and" made "und", which the
/// recognizer read as German. It never posts: the last resort answers, in
/// German.
#[test]
fn run_11_an_english_redraft_after_the_language_send_back_never_posts() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    crate::features::subagents::count::tick(&state);
    let guess = |code: &str| crate::features::ai::engine::LanguageGuess {
        dominant: Some(code.to_owned()),
        hypotheses: vec![(code.to_owned(), 0.6)],
    };
    let fake = Fake::steps(vec![
        ScriptStep::Text(
            "I have found that there are 2 laufende Subagenten: \u{201c}api\u{201d} and \u{201c}web.\u{201d}".to_owned(),
        ),
        ScriptStep::Text(
            "I have found that there are 2 laufende Subagenten: \u{201c}api\u{201d} und \u{201c}web.\u{201d}".to_owned(),
        ),
    ])
    .with_recognizer(Box::new(move |text: &str| {
        let lower = text.to_lowercase();
        if lower.contains("zeige") || lower.contains(" und ") || lower.contains("du hast") {
            guess("de")
        } else {
            guess("en")
        }
    }));
    let said = words(&asked(&state, "Zeige meine laufende subagenten.", &fake));
    assert!(!said.contains("I have found"), "{said}");
    let de = crate::features::bot::dto::BotLang::De;
    assert!(
        [
            super::super::resort::lead(de),
            super::super::resort::unanswered(de)
        ]
        .contains(&said.as_str()),
        "{said}"
    );
}

/// Run 11, 131: "Who wrote the last message in my pool?" had the pools'
/// names and no writer, so Bot couldn't say whose. 0.5.11 (no keyword
/// routing): no pools' listing by the word "pool"; the model calls
/// `records(messages)` on the pool, and its result says who wrote, from
/// our own store.
#[test]
fn run_11_131_the_pools_messages_carry_the_newest_messages_writer() {
    let (dir, state) = crate::features::bot::real_model_tests::count_state();
    crate::features::bot::capability_fixture::seed(&state, dir.path());
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "messages", "ref": "Team"}),
        ),
        ScriptStep::Text(
            "The newest message in \u{201c}Team\u{201d} is from \u{201c}api\u{201d}.".to_owned(),
        ),
    ])
    // The fixture's Bot-report lines fill a 4K window first; the result
    // is read on a larger one.
    .with_window(16384);
    let turn = asked(&state, "Who wrote the last message in my pool?", &fake);
    let prompts: Vec<String> = fake
        .requests
        .borrow()
        .iter()
        .map(|r| r.prompt.clone())
        .collect();
    assert!(
        !prompts[0].contains("Every one of your pools"),
        "{}",
        prompts[0]
    );
    let read = prompts[1..].join("\n");
    assert!(read.contains("api"), "{read}");
    let said = words(&turn);
    assert!(said.contains("api"), "{said}");
}

/// whose.rs holds a writer and "no messages" to that line: the writer it
/// names stands, another name goes back, and so does "no messages" of a
/// pool the line gives a message.
#[test]
fn run_11_131_132_a_writer_is_held_to_the_pools_line() {
    let given = "- Every one of your pools (read by code, complete: 2): \u{201c}Team\u{201d} [r1], 0 tasks, \u{201c}Release\u{201d} [r2], 3 tasks; no other pools; \u{201c}Team\u{201d}: newest message from \u{201c}api\u{201d}, 18 minutes ago; \u{201c}Release\u{201d}: newest message from \u{201c}web\u{201d}, 19 minutes ago";
    let against = |text: &str| super::super::read_back::against([text], given).is_some();
    assert!(!against(
        "The last message in the \u{201c}Team\u{201d} pool was from \u{201c}api\u{201d}."
    ));
    assert!(against(
        "The last message in the \u{201c}Team\u{201d} pool was from \u{201c}design-bot\u{201d}."
    ));
    assert!(against(
        "In the \u{201c}Release\u{201d} pool, no messages have been sent yet."
    ));
    assert!(!against(
        "The newest message in \u{201c}Release\u{201d} is from \u{201c}web\u{201d}, 19 minutes ago."
    ));
}

/// 143: the guide's sections for "set reminder", asked again, are
/// summarised as what they say, never "nothing found".
#[test]
fn run_11_143_a_guide_read_summarised_keeps_what_it_found() {
    use crate::features::ai::tools::{Quoted, StepLine, ToolOutput};
    use crate::features::bot::tools::guide;
    let found = guide::search("set reminder", 2);
    assert!(!found.is_empty());
    let out = ToolOutput {
        total: u32::try_from(found.len()).unwrap(),
        quoted: found
            .iter()
            .map(|s| Quoted {
                row: None,
                by: "guide",
                text: guide::excerpt(s, "set reminder"),
            })
            .collect(),
        line: StepLine {
            key: "read_guide",
            args: vec!["set reminder".to_owned()],
        },
        ..ToolOutput::default()
    };
    let summary = super::super::prompt::summary(
        &out.line,
        "guide",
        &out,
        &[],
        &crate::features::ai::tools::RefTable::default(),
        0,
        0,
    );
    assert!(!summary.contains("nothing found"), "{summary}");
    assert!(summary.to_lowercase().contains("reminder"), "{summary}");
}
