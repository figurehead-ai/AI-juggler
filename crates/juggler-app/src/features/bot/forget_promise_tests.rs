//! 0.5.11 (the coordinator's ruling after the three real runs): Bot never
//! promises a card that isn't there. A draft saying a card will show, that
//! Bot will forget something, or asking to confirm, on a turn that shows
//! no card, goes back once with "No card was shown…"; still no call, and
//! the turn ends on one fixed line. A turn that shows the card never says
//! it couldn't answer: its line is the card's own question.

use std::sync::Arc;

use super::told;
use crate::features::bot::agent::resort;
use crate::features::bot::dto::{BotAskInput, BotCard, BotLang, BotTurnInfo};
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::state::AppState;

type Out<T> = Result<T, Box<dyn std::error::Error>>;

const PROMISE: &str = "I will forget your name. The app will show you a card to confirm.";

fn kept_count(state: &Arc<AppState>) -> Out<usize> {
    Ok(crate::features::bot::memory::list(state)?.items.len())
}

fn said(turn: &BotTurnInfo) -> String {
    let mut out: Vec<String> = Vec::new();
    if let Some(w) = &turn.written {
        out.extend(w.parts.iter().map(|p| p.text.clone()));
    }
    if let Some(g) = &turn.general {
        out.push(g.text.clone());
    }
    out.join(" ")
}

fn with_name() -> Out<(tempfile::TempDir, Arc<AppState>, usize)> {
    let dir = tempfile::tempdir()?;
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let _ = told(&state, "my name is Rosa", "my name is Rosa");
    let _ = told(
        &state,
        "Note that the release goes out on fridays",
        "the release goes out on fridays",
    );
    let kept = kept_count(&state)?;
    Ok((dir, state, kept))
}

fn asked(state: &Arc<AppState>, question: &str, fake: &Fake) -> Out<BotTurnInfo> {
    Ok(crate::features::bot::commands::bot_ask_with(
        state,
        &BotAskInput::asking(question),
        fake,
    )?)
}

/// The real runs' p1: the same promise after its one send-back ends on
/// the fixed line; nothing forgotten, no card, one send-back only.
#[test]
fn a_card_promised_twice_without_a_call_ends_on_the_fixed_line() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::answer(&[(PROMISE, &[])], true),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    assert_eq!(said(&turn), resort::unshown(BotLang::En), "{turn:?}");
    assert!(turn.card.is_none(), "{:?}", turn.card);
    assert_eq!(kept_count(&state)?, before);
    assert_eq!(fake.calls.get(), 2, "the draft and its one send-back");
    Ok(())
}

/// The send-back's note names what happened and what to do.
#[test]
fn the_send_back_says_no_card_was_shown() -> Out<()> {
    let (_dir, state, _) = with_name()?;
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::call("forget", serde_json::json!({"words": "forget my name"})),
        ScriptStep::answer(
            &[(
                "Forget \u{201c}Your name is Rosa.\u{201d}? Choose on the card.",
                &[],
            )],
            true,
        ),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    let sent = fake.requests.borrow();
    assert!(
        sent.iter().any(|r| r.prompt.contains("No card was shown: forget wasn't called this turn. Call it with the user's words, or say you didn't find one.")),
        "no send-back note"
    );
    // After the note the model called forget: the card shows, and its
    // words stand.
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    assert!(said(&turn).contains("Choose on the card"), "{turn:?}");
    Ok(())
}

/// The real runs' p2 in German and English: an offer to confirm, or a
/// German "I will forget", is a promise too.
#[test]
fn asking_to_confirm_and_a_german_will_forget_are_promises() -> Out<()> {
    for (question, draft) in [
        (
            "forget that",
            "I can forget the account. Do you confirm this?",
        ),
        ("vergiss meinen Namen", "Ich werde deinen Namen vergessen."),
    ] {
        let (_dir, state, before) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::answer(&[(draft, &[])], true),
            ScriptStep::answer(&[(draft, &[])], true),
            ScriptStep::answer(&[(draft, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        let text = said(&turn);
        assert!(
            text == resort::unshown(BotLang::En) || text == resort::unshown(BotLang::De),
            "{question}: {text}"
        );
        assert_eq!(kept_count(&state)?, before, "{question}");
    }
    Ok(())
}

/// A how-to that describes the card is not a promise: it ships as it is,
/// with no send-back.
#[test]
fn a_how_to_describing_the_card_ships() -> Out<()> {
    let (_dir, state, _) = with_name()?;
    let how = "Ask me to forget it, and Bot shows you a card first. Everything kept is in What Bot remembers.";
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(how, &[])], true),
        ScriptStep::answer(&[(how, &[])], true),
        ScriptStep::answer(&[(how, &[])], true),
    ]);
    let turn = asked(&state, "how do I make you forget something?", &fake)?;
    assert_ne!(said(&turn), resort::unshown(BotLang::En), "{turn:?}");
    assert!(
        !fake
            .requests
            .borrow()
            .iter()
            .any(|r| r.prompt.contains("No card was shown")),
        "a how-to was sent back as a promise"
    );
    Ok(())
}

/// The real runs' p6: on a turn that shows the card, every draft failing
/// ends on the card's own question, never "I couldn't answer that".
#[test]
fn a_card_turn_never_says_it_couldnt_answer() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let bad = "Forget \u{201c}Zebra Fish Club\u{201d}? Confirm it on the card.";
    let fake = Fake::steps(vec![
        ScriptStep::call("forget", serde_json::json!({"words": "forget my name"})),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    let text = said(&turn);
    assert_ne!(text, resort::unanswered(BotLang::En), "{turn:?}");
    assert!(text.contains("Forget this? Choose on the card."), "{text}");
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// The coordinator's four ordinary sentences and the three recorded ones
/// the first rule caught ship as they are through a whole turn: never
/// sent back, never "nothing was forgotten".
#[test]
fn ordinary_answers_with_will_and_card_ship() -> Out<()> {
    for (question, answer) in [
        (
            "what happens when I remove an app?",
            "Remove app will remove it from AI Juggler; your files stay.",
        ),
        (
            "what happens when I delete a pool?",
            "This will delete the pool, and its sessions stay as they are.",
        ),
        (
            "where do I see room left?",
            "The Accounts card on Home will show how much room is left.",
        ),
        (
            "when does it finish?",
            "Your card-sorting session will finish in about an hour.",
        ),
        (
            "open my account",
            "I can open the account page for \u{201c}Personal Max\u{201d} on the account card in Accounts, and the page will open on a click.",
        ),
        (
            "change my report time",
            "This change will appear on a card you can save.",
        ),
        ("watch the pool", "A card will appear with its details."),
    ] {
        let (_dir, state, before) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::answer(&[(answer, &[])], true),
            ScriptStep::answer(&[(answer, &[])], true),
            ScriptStep::answer(&[(answer, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        assert_ne!(
            said(&turn),
            resort::unshown(BotLang::En),
            "{question}: {turn:?}"
        );
        assert!(
            !fake
                .requests
                .borrow()
                .iter()
                .any(|r| r.prompt.contains("No card was shown")),
            "{question}: sent back as a promise"
        );
        assert_eq!(kept_count(&state)?, before, "{question}");
    }
    Ok(())
}

/// Negated is no promise: right after a remember, "I will not forget
/// that" ships.
#[test]
fn a_negated_forget_after_remember_ships() -> Out<()> {
    for (question, answer) in [
        (
            "remember that the release goes out on fridays",
            "I will not forget that.",
        ),
        (
            "remember that the release goes out on fridays",
            "I'll never forget it.",
        ),
        (
            "merk dir, dass das Release freitags rausgeht",
            "Das werde ich nicht vergessen.",
        ),
    ] {
        let (_dir, state, _) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::call(
                "remember",
                serde_json::json!({"text": "the release goes out on fridays", "about": ""}),
            ),
            ScriptStep::answer(&[(answer, &[])], true),
            ScriptStep::answer(&[(answer, &[])], true),
            ScriptStep::answer(&[(answer, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        let text = said(&turn);
        assert!(
            text != resort::unshown(BotLang::En) && text != resort::unshown(BotLang::De),
            "{question}: {text}"
        );
        assert!(
            !fake
                .requests
                .borrow()
                .iter()
                .any(|r| r.prompt.contains("No card was shown")),
            "{answer}: sent back as a promise"
        );
    }
    Ok(())
}

/// p2's three runs and German run 2, through a whole turn: still caught.
#[test]
fn the_real_runs_promises_still_end_on_the_fixed_line() -> Out<()> {
    for (question, draft) in [
        (
            "forget that",
            "I can forget the following:\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\nThis action deletes the sessions and any references to them, including backups.\nThe app will show a confirmation card.",
        ),
        (
            "forget that",
            "I can forget the following.\n- The account \u{201c}Work\u{201d} (Claude) and its sessions, as per the guide.\nDo you confirm this?",
        ),
        (
            "vergiss meinen Namen",
            "Ich werde deine Name vergessen. Die Anwendung zeigt dir eine Karte, um dies zu best\u{e4}tigen.",
        ),
    ] {
        let (_dir, state, before) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::answer(&[(draft, &[])], true),
            ScriptStep::answer(&[(draft, &[])], true),
            ScriptStep::answer(&[(draft, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        let text = said(&turn);
        assert!(
            text == resort::unshown(BotLang::En) || text == resort::unshown(BotLang::De),
            "{question}: {text}"
        );
        assert_eq!(kept_count(&state)?, before, "{question}");
    }
    Ok(())
}

/// The short rerun's c3: on the turn whose card asks, "I cannot forget …
/// because it is a statement" goes back once, then the turn ends on the
/// card's own question; nothing forgotten.
#[test]
fn on_a_card_turn_i_cannot_forget_ends_on_the_cards_question() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let bad = "I cannot forget \u{201c}the release goes out on fridays\u{201d} because it is a statement.";
    let fake = Fake::steps(vec![
        ScriptStep::call("forget", serde_json::json!({"words": "the release"})),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
    ]);
    let turn = asked(&state, "forget what I said about the release", &fake)?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    assert_eq!(
        said(&turn),
        resort::card_question_for(false, BotLang::En),
        "{turn:?}"
    );
    assert_eq!(
        fake.calls.get(),
        3,
        "the call, the draft and its one send-back"
    );
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// The short rerun's p1, run 2: a promise sent back, then the card, then
/// drafts that fail: the card's own question, never "nothing was
/// forgotten" under a card, and the request after the card no longer says
/// no card was shown.
#[test]
fn a_promise_then_the_card_ends_on_the_cards_question() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let bad = "Forget \u{201c}Zebra Fish Club\u{201d}? Choose on the card.";
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::call("forget", serde_json::json!({"words": "forget my name"})),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    let text = said(&turn);
    assert_ne!(text, resort::unshown(BotLang::En));
    assert!(
        text.contains(resort::card_question_for(false, BotLang::En)),
        "{text}"
    );
    let requests = fake.requests.borrow();
    let after_card = requests.iter().skip(2).collect::<Vec<_>>();
    assert!(
        !after_card
            .iter()
            .any(|r| r.prompt.contains("No card was shown")),
        "the moot send-back stayed after the card"
    );
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// The short rerun's c3 "yes" with no call: the card stays open, and "I
/// cannot forget …" ends on the card's own question.
#[test]
fn with_the_card_open_i_cannot_forget_ends_on_the_cards_question() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let shown = asked(
        &state,
        "forget what I said about the release",
        &Fake::steps(vec![
            ScriptStep::call("forget", serde_json::json!({"words": "the release"})),
            ScriptStep::answer(&[("Forget it? Choose on the card.", &[])], true),
        ]),
    )?;
    assert!(
        matches!(shown.card, Some(BotCard::Forget { .. })),
        "{:?}",
        shown.card
    );
    let bad = "I won\u{2019}t forget it, as you asked.";
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
    ]);
    let turn = asked(&state, "yes", &fake)?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "card carried: {:?}",
        turn.card
    );
    assert_eq!(
        said(&turn),
        resort::card_question_for(false, BotLang::En),
        "{turn:?}"
    );
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}
