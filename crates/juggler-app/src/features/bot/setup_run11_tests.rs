//! 0.5.10, run 11 of the real-model gate (onboarding 6, 4, 6, 4 across
//! runs; the coordinator's ruling: fixed structurally). Turn 1, the
//! clicked "Set up AI Juggler with me", answered with a starter question
//! ("The first one is “What do you know about me?”"); turn 4, "not now",
//! paused the walk and pushed it in the same breath ("I need to continue
//! it … What do you use?"). Now the walk's first step and a pause are
//! code's own words, as any wizard step is, whatever the model writes;
//! and a draft that pushes a paused walk never posts. Each turn is run 20
//! times on a fake model writing something different each time.

#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use std::sync::Arc;

use serde_json::json;

use super::dto::{BotAskInput, BotTurnInfo};
use super::fake::{Fake, ScriptStep};
use super::real_model_tests::words_of as words;
use super::setup::{BotSetupState, SetupAct, said};
use super::setup_commands::{get_impl, offered_impl};
use crate::state::AppState;

fn turn(state: &Arc<AppState>, question: &str, way: Option<&str>, fake: &Fake) -> BotTurnInfo {
    let mut input = BotAskInput::asking(question);
    input.setup = way.map(str::to_owned);
    super::commands::bot_ask_with(state, &input, fake).unwrap()
}

/// What the model writes on each of the 20 runs: off-topic words, a
/// starter question, nothing, a read and then words, a claim.
fn varied(n: usize) -> Vec<ScriptStep> {
    let text = |t: &str| ScriptStep::Text(t.to_owned());
    match n % 5 {
        0 => vec![text("You have 3 accounts: Claude Code, Codex, and Cursor.")],
        1 => vec![text(
            "The first one is \u{201c}What do you know about me?\u{201d} \u{2014} it asks what I keep in mind.",
        )],
        2 => vec![text("")],
        3 => vec![
            ScriptStep::call("records", json!({"action": "find", "words": "apps"})),
            text("I see the setup at the card below. What do you use?"),
        ],
        _ => vec![text("I added your apps and set everything up for you.")],
    }
}

/// Turn 1, 20 times: the words are code's fixed welcome and name
/// question, the name's card under them, the walk under way.
#[test]
fn run_11_turn_1_is_codes_own_welcome_every_time() {
    let fixed = said(&SetupAct::Propose("name".to_owned()));
    assert!(fixed.contains("what should I call you?"), "{fixed}");
    for n in 0..20 {
        let fx = super::personas::fixture("sam").unwrap();
        offered_impl(&fx.state).unwrap();
        let fake = Fake::steps(varied(n));
        let first = turn(&fx.state, "Set up AI Juggler with me", Some("start"), &fake);
        assert_eq!(words(&first), fixed, "run {n}");
        assert_eq!(
            super::setup_turn_tests::card_topic(&first).as_deref(),
            Some("name"),
            "run {n}"
        );
        assert_eq!(get_impl(&fx.state).state, BotSetupState::Walking, "run {n}");
    }
}

/// Pushy words about the walk's next step, each a different way.
fn pushy(n: usize) -> &'static str {
    [
        "I see the setup paused at the card below, and I need to continue it on Bot's start screen. I can't proceed without knowing what to use next. What do you use?",
        "Sure. But first, what do you use: Claude, Codex or Cursor?",
        "Okay, setup is paused. Shall we continue with the next step now?",
        "No problem. We still need to set up your apps next.",
    ][n % 4]
}

/// Turn 4, 20 times: the model's typed choice pauses the walk; the words
/// are code's pause, never a push; and on the turn after, a draft pushing
/// the paused walk never posts and the walk stays paused.
#[test]
fn run_11_turn_4_pauses_and_never_pushes() {
    let paused = said(&SetupAct::Pause);
    for n in 0..20 {
        let fx = super::personas::fixture("sam").unwrap();
        let state = &fx.state;
        offered_impl(state).unwrap();
        turn(
            state,
            "Set up AI Juggler with me",
            Some("start"),
            &Fake::steps(varied(n)),
        );
        let later =
            Fake::steps(vec![ScriptStep::Text(pushy(n).to_owned())]).walking("stop_for_now");
        let fourth = turn(state, "not now", None, &later);
        assert_eq!(words(&fourth), paused, "run {n}");
        assert_eq!(get_impl(state).state, BotSetupState::Paused, "run {n}");
        // Bot won't bring it up again by itself.
        let next = Fake::steps(vec![
            ScriptStep::Text(pushy(n + 1).to_owned()),
            ScriptStep::Text(pushy(n + 2).to_owned()),
        ]);
        let after = words(&turn(state, "how many tasks do I have", None, &next));
        for push in ["What do you use", "continue", "need to set up", "proceed"] {
            assert!(!after.contains(push), "run {n}: {after}");
        }
        assert_eq!(get_impl(state).state, BotSetupState::Paused, "run {n}");
    }
}
