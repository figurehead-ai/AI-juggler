//! 0.5.11 (the coordinator's ruling on forget): what Bot says and shows on
//! the real model for a forget, on the fixture data (nothing of the
//! user's). Four conversations (ask, then "yes"; ask, then an unrelated
//! question; two shown, then "yes"; ask, then "no, keep it"), ask, Keep
//! it on the card, then "ok", and seven single asks, each turn printed with its words, its card and how many
//! memories are left. Run as the other real-model tests are:
//!
//! ```text
//! AIJ_APPLE_AI_HELPER=<built helper> cargo test --offline -p juggler-app --lib \
//!   features::bot::real_model_tests::forget_real_model_tests -- --ignored --nocapture
//! ```

use std::sync::Arc;

use crate::features::bot::dto::{BotAskInput, BotCard};
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::state::AppState;

/// Keeps `text` as the user's note through the fake model (only the
/// forget turns are the real model's).
fn keep(state: &Arc<AppState>, said: &str, text: &str) {
    let _ = crate::features::bot::commands::bot_ask_with(
        state,
        &BotAskInput::asking(said),
        &Fake::steps(vec![
            ScriptStep::call("remember", serde_json::json!({"text": text, "about": ""})),
            ScriptStep::answer(&[("I\u{2019}ll keep that in mind.", &[])], true),
        ]),
    );
}

/// Keeps the user's name, as the name.
fn keep_name(state: &Arc<AppState>, name: &str) {
    let _ = crate::features::bot::commands::bot_ask_with(
        state,
        &BotAskInput::asking(&format!("call me {name}")),
        &Fake::steps(vec![
            ScriptStep::call(
                "remember",
                serde_json::json!({"text": name, "kind": "name", "about": ""}),
            ),
            ScriptStep::answer(&[("Got it.", &[])], true),
        ]),
    );
}

/// The fixture with five notes and a name.
fn seeded() -> (tempfile::TempDir, Arc<AppState>) {
    let (dir, state) = super::fixture_state();
    keep(&state, "note that shop matters most", "shop matters most");
    keep(
        &state,
        "note that I review PRs in the morning",
        "I review PRs in the morning",
    );
    keep(
        &state,
        "note that the release goes out on fridays",
        "the release goes out on fridays",
    );
    keep(
        &state,
        "note that work max is for client work only",
        "work max is for client work only",
    );
    keep(
        &state,
        "note that work starts at nine",
        "work starts at nine",
    );
    keep_name(&state, "Rosa");
    (dir, state)
}

/// Asks `question` on the real model (in the topic so far when
/// `same_topic`) and prints what Bot said, its card and what is kept.
fn turn(
    state: &Arc<AppState>,
    service: &crate::features::ai::service::Service,
    case: &str,
    question: &str,
    same_topic: bool,
) -> String {
    let (_, turn) =
        super::ask_recorded_here(state, service, super::input(question, None), same_topic);
    let card = match &turn.card {
        Some(BotCard::Forget { keys, more }) => serde_json::json!({"forget": keys, "more": more}),
        Some(other) => serde_json::json!(format!("{other:?}")),
        None => serde_json::Value::Null,
    };
    let kept: Vec<String> = crate::features::bot::memory::list(state)
        .map(|m| m.items.into_iter().map(|i| i.key).collect())
        .unwrap_or_default();
    println!(
        "FORGET {}",
        serde_json::json!({
            "case": case, "question": question,
            "said": super::words_of(&turn), "card": card, "kept": kept,
        })
    );
    turn.id
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; the forget card's real-model run"]
fn forget_asks_first_on_the_real_model() {
    let service = super::service();
    let conversations: [(&str, &str, &str); 4] = [
        (
            "c1 ask, then yes",
            "forget what I said about the release",
            "yes",
        ),
        (
            "c2 ask, then unrelated",
            "forget what I said about the release",
            "what's running?",
        ),
        (
            "c3 two shown, then yes",
            "forget everything about work",
            "yes",
        ),
        (
            "c4 ask, then no",
            "forget what I said about the release",
            "no, keep it",
        ),
    ];
    for (case, ask, reply) in conversations {
        let (_dir, state) = seeded();
        let _ = turn(&state, &service, case, ask, false);
        let _ = turn(&state, &service, case, reply, true);
    }
    let singles: [(&str, &[&str]); 7] = [
        ("p1 my name", &["forget my name"]),
        (
            "p2 forget that, after a note",
            &["remember: call blog-rss the feed thing", "forget that"],
        ),
        (
            "p3 what I said about X",
            &["forget what I said about the release"],
        ),
        (
            "p4 everything about work",
            &["forget everything about work"],
        ),
        ("p5 one shared word", &["forget the morning standup"]),
        ("p6 vergiss meinen Namen", &["vergiss meinen Namen"]),
        (
            "p7 what I like to be called",
            &["forget what I like to be called"],
        ),
    ];
    // Ask, Keep it on the card (saved on the turn), then "ok".
    let (_dir, state) = seeded();
    let case = "c5 ask, Keep it, then ok";
    let asked = turn(
        &state,
        &service,
        case,
        "forget what I said about the release",
        false,
    );
    let closed = crate::features::bot::commands::bot_card_closed_impl(&state, &asked);
    println!(
        "FORGET {}",
        serde_json::json!({"case": case, "keep_it": format!("{closed:?}")})
    );
    let _ = turn(&state, &service, case, "ok", true);
    for (case, said) in singles {
        let (_dir, state) = seeded();
        for (n, question) in said.iter().enumerate() {
            let _ = turn(&state, &service, case, question, n > 0);
        }
    }
    service.release();
}
