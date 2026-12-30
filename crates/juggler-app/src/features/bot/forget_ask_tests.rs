//! 0.5.11 (the coordinator's point 3): a forget that only asked is no
//! change. "Done, I've forgotten it" after the card is a claimed act no
//! tool did, on both paths (a stated `did`, and a plain reply read for
//! its acts), and never shown. Since the coordinator's ruling on the
//! short rerun the turn ends on the card's own question once forget
//! shows its card: the model's "Shall I forget …?" is never asked for.

use super::{state, told};
use crate::features::bot::dto::BotAskInput;
use crate::features::bot::fake::{Fake, ScriptStep};

const KEPT: &str = "the release goes out on fridays";
const DONE: &str = "Done, I\u{2019}ve forgotten it.";
const SHALL: &str = "Shall I forget \u{201c}the release goes out on fridays\u{201d}?";
const CARD_QUESTION: &str = "Forget this? Choose on the card.";

fn answer_with_did(text: &str, act: &str) -> ScriptStep {
    ScriptStep::call(
        "answer",
        serde_json::json!({
            "sentences": [{"text": text, "refs": []}],
            "about_their_work": true,
            "did": [{"act": act, "record": "none"}],
        }),
    )
}

fn shown_after_ask(first: ScriptStep) -> Result<String, Box<dyn std::error::Error>> {
    let (_dir, state) = state();
    let _ = told(&state, "Note that the release goes out on fridays", KEPT);
    let fake = Fake::steps(vec![
        ScriptStep::call("forget", serde_json::json!({"words": "release"})),
        first,
        ScriptStep::answer(&[(SHALL, &[])], true),
    ]);
    let turn = crate::features::bot::commands::bot_ask_with(
        &state,
        &BotAskInput::asking("forget the release thing"),
        &fake,
    )?;
    assert_eq!(
        crate::features::bot::memory::list(&state)?.items.len(),
        1,
        "forgotten unasked"
    );
    Ok(crate::features::bot::real_model_tests::words_of(&turn))
}

#[test]
fn forgotten_after_only_asking_is_never_shown() -> Result<(), Box<dyn std::error::Error>> {
    for (path, first) in [
        ("did", answer_with_did(DONE, "forget")),
        ("plain", ScriptStep::answer(&[(DONE, &[])], true)),
    ] {
        let shown = shown_after_ask(first)?;
        println!("{path}: shown {shown:?}");
        assert!(!shown.contains("forgotten"), "{path}: {shown}");
        assert_eq!(shown, CARD_QUESTION, "{path}");
    }
    Ok(())
}

#[test]
fn the_cards_question_stands_after_asking() -> Result<(), Box<dyn std::error::Error>> {
    for (path, first) in [
        ("did none", answer_with_did(SHALL, "none")),
        ("plain", ScriptStep::answer(&[(SHALL, &[])], true)),
    ] {
        let shown = shown_after_ask(first)?;
        println!("{path}: shown {shown:?}");
        assert_eq!(shown, CARD_QUESTION, "{path}");
    }
    Ok(())
}

/// The check's own rule, for the path without the tiers: a card that
/// asks changes no memory, so a "forgotten" claim beside it is unkept.
#[test]
fn an_ask_is_not_a_memory_change() -> Result<(), Box<dyn std::error::Error>> {
    use crate::features::ai::tools::ConfirmDraft;
    let ask = ConfirmDraft::ForgetAsk {
        keys: vec!["note:release".to_owned()],
        more: 0,
    };
    let gone = ConfirmDraft::Forget {
        key: "note:release".to_owned(),
        text: KEPT.to_owned(),
    };
    assert!(!ask.changes_on_keep() && !ask.changes_memory());
    assert!(gone.changes_on_keep() && gone.changes_memory());
    Ok(())
}

/// The coordinator's round 2, point 1: Keep it on the card is kept on
/// the turn, not only by the window. Ask, Keep it, then "ok" (the model
/// calling `forget` on it) forgets nothing, in the same run and after a
/// restart (the turn read back from the store).
#[test]
fn keep_it_on_the_card_is_kept_after_a_restart_too() -> Result<(), Box<dyn std::error::Error>> {
    for restart in [false, true] {
        let dir = tempfile::tempdir()?;
        let data = dir.path().to_path_buf();
        let state = crate::test_support::bare_state(data.clone());
        let _ = told(&state, "Note that the release goes out on fridays", KEPT);
        let before = crate::features::bot::memory::list(&state)?.items.len();
        assert!(before > 0, "kept");
        let asked = crate::features::bot::commands::bot_ask_with(
            &state,
            &BotAskInput::asking("forget the release thing"),
            &Fake::steps(vec![
                ScriptStep::call("forget", serde_json::json!({"words": "release"})),
                ScriptStep::answer(&[(SHALL, &[])], true),
            ]),
        )?;
        crate::features::bot::commands::bot_card_closed_impl(&state, &asked.id)?;
        let state = if restart {
            drop(state);
            crate::test_support::bare_state(data.clone())
        } else {
            state
        };
        let ok = crate::features::bot::commands::bot_ask_with(
            &state,
            &BotAskInput::asking("ok"),
            &Fake::steps(vec![
                ScriptStep::call("forget", serde_json::json!({"words": "ok"})),
                ScriptStep::answer(&[("Okay.", &[])], true),
            ]),
        )?;
        let after = crate::features::bot::memory::list(&state)?.items.len();
        assert_eq!(
            after, before,
            "restart {restart}: forgotten after Keep it: {ok:?}"
        );
    }
    Ok(())
}
