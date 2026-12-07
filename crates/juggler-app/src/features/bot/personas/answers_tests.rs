//! 0.5.7: the persona bank's failures held by code, over the personas'
//! own fixtures, with a scripted model (no engine): what Bot shows when
//! the model writes what the real engine wrote.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use crate::features::bot::commands::bot_ask_with;
use crate::features::bot::dto::{BotAskInput, BotHere, BotOutcome, BotTurnInfo};
use crate::features::bot::fake::{Fake, ScriptStep};

fn asked(fx: &super::Fixture, screen: &str, question: &str, model: &Fake) -> BotTurnInfo {
    let input = BotAskInput {
        question: question.to_owned(),
        scope: None,
        again: None,
        refs: Vec::new(),
        here: Some(BotHere {
            screen: screen.to_owned(),
            ..BotHere::default()
        }),
    };
    bot_ask_with(&fx.state, &input, model).unwrap()
}

/// The run's kept steps, tool and outcome each (for a failure's message).
fn steps(fx: &super::Fixture, turn: &BotTurnInfo) -> Vec<String> {
    let storage = fx.state.storage.lock().unwrap();
    turn.looked
        .run
        .as_deref()
        .map(|run| {
            storage
                .bot_jobs()
                .steps(run, 0, 50)
                .unwrap_or_default()
                .into_iter()
                .map(|s| format!("{}:{}", s.tool.unwrap_or_default(), s.outcome))
                .collect()
        })
        .unwrap_or_default()
}

fn words(turn: &BotTurnInfo) -> String {
    turn.written
        .as_ref()
        .map(|w| {
            w.parts
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// Must 5 (Maya, Home; the coordinator's first fix): Apple's model
/// answered as a human assistant would, citing `unknown_ref`; the answer
/// was refused and a recital shipped 36 s later. The handles are hints:
/// the sentences are linked to the records they name, held to them, and
/// shown. The fixture holds no words of checkout-tests' question (the
/// real run read them from the conversation), so the first sentence
/// keeps to what it holds; the words of an asking session's question are
/// held by `check.rs`'s own test. The transcript cut the second sentence
/// after "The billing-migration sess"; its words keep to the record (at
/// its limit, Work Max 96 % used, not out).
#[test]
fn must_5_the_human_answer_with_unknown_refs_is_shown() {
    let fx = super::fixture("maya").unwrap();
    let said = [
        "The checkout-tests session asks you.",
        "The billing-migration session stopped at its limit.",
    ];
    let model = Fake::steps(vec![ScriptStep::answer(
        &[(said[0], &["unknown_ref"]), (said[1], &["unknown_ref"])],
        true,
    )]);
    let turn = asked(&fx, "Home", "What needs me?", &model);
    assert_eq!(
        turn.outcome,
        BotOutcome::Answered,
        "{:?}",
        steps(&fx, &turn)
    );
    assert_eq!(words(&turn), said.join(" "), "{:?}", steps(&fx, &turn));
    // One step: no retry.
    assert_eq!(model.requests.borrow().len(), 1);
    let rows: Vec<&str> = turn.rows.iter().map(|r| r.title.as_str()).collect();
    assert!(rows.contains(&"checkout-tests"), "{rows:?}");
    assert!(rows.contains(&"billing-migration"), "{rows:?}");
    // Still held to the records: billing-migration isn't asking.
    let wrong = Fake::steps(vec![ScriptStep::answer(
        &[(
            "The billing-migration session asks you to delete the old fixtures.",
            &["unknown_ref"],
        )],
        true,
    )]);
    let turn = asked(&fx, "Home", "What needs me?", &wrong);
    assert!(
        !words(&turn).contains("billing-migration session asks"),
        "{turn:#?}"
    );
}

/// Must 4 (Sam, on Bot): "You have 3 pools." was sent back (one is an
/// empty project pool Pools doesn't list), the rewrite failed too, and
/// the run ended on "I couldn't find anything on that." It ends on code's
/// own count of pools instead.
#[test]
fn must_4_a_failed_pools_count_ends_on_codes_own_count() {
    let fx = super::fixture("sam").unwrap();
    let model = Fake::steps(vec![
        ScriptStep::answer(&[("You have 3 pools.", &[])], true),
        ScriptStep::answer(&[("You have 3 pools.", &[])], true),
        ScriptStep::answer(&[("You have 3 pools.", &[])], true),
    ]);
    let turn = asked(&fx, "Bot", "How many pools?", &model);
    let said = words(&turn);
    assert!(!said.contains("couldn't find"), "{said}");
    assert!(said.contains("You haven't made any pools."), "{said}");
    assert!(said.contains("automatically"), "{said}");
}

/// Must 32 (Rosa, Accounts, "how much room on my claude"; Apple's plain
/// reply, control case 20): "I can't determine how much room is left on
/// your Claude, as I don't have access to that information." A plain
/// reply is the answer (its sentences linked and checked by code), and
/// one saying Bot can't read what `records` reads is sent back with the
/// read that answers it, never shown.
#[test]
fn must_32_a_plain_reply_saying_it_cant_read_is_sent_back() {
    let fx = super::fixture("rosa").unwrap();
    let denial = "I can't determine how much room is left on your Claude, as I don't have access to that information.";
    let model = Fake::steps(vec![
        ScriptStep::Text(denial.to_owned()),
        ScriptStep::Text(denial.to_owned()),
        ScriptStep::Text(denial.to_owned()),
    ]);
    let turn = asked(&fx, "Accounts", "how much room on my claude", &model);
    assert!(!words(&turn).contains("access"), "{}", words(&turn));
    let requests = model.requests.borrow();
    assert!(requests.len() >= 2, "{:?}", steps(&fx, &turn));
    assert!(
        requests[1]
            .prompt
            .contains("You said you can't read something you can"),
        "{}",
        requests[1].prompt
    );
}

/// Must 8 (Devon, on Bot, "How many pools are there?"; Apple's plain
/// reply, control case 25): "You have 6 pools." where 1 is Devon's own
/// and 5 AI Juggler made, one of them empty. The plain reply is the
/// answer, sent back for the split; a failed retry ends on code's count,
/// in Pools' own words.
#[test]
fn must_8_a_plain_pools_total_ends_on_who_made_them() {
    let fx = super::fixture("devon").unwrap();
    let model = Fake::steps(vec![
        ScriptStep::Text("You have 6 pools.".to_owned()),
        ScriptStep::Text("You have 6 pools.".to_owned()),
        ScriptStep::Text("You have 6 pools.".to_owned()),
    ]);
    let turn = asked(&fx, "Bot", "How many pools are there?", &model);
    let said = words(&turn);
    assert!(
        said.contains("automatically"),
        "{said} {:?}",
        steps(&fx, &turn)
    );
    assert!(!said.contains("6 pools"), "{said}");
}

/// Class E's word classes: a denial of reach is caught, an answer that
/// found nothing is not.
#[test]
fn a_denial_of_reach_is_told_apart_from_finding_nothing() {
    use crate::features::bot::agent::answer::denies_reach_for_test as denies;
    assert!(denies("i can't directly read the cost."));
    assert!(denies("i don't have access to that information."));
    assert!(denies("i'm not able to view your usage."));
    assert!(!denies("i can't find a session named api."));
    assert!(!denies("i don't see any failed sessions."));
    assert!(!denies("ai juggler doesn't track that account's cost."));
}
