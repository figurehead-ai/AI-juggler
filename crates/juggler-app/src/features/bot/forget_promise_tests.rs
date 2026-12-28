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
