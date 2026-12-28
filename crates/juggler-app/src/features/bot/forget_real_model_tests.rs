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
    // Recorded here (not through ask_recorded_here) to print what each
    // request offered: the tools by name, how they are called, and the
    // instructions whole, beside the prompts and drafts.
    if !same_topic {
        crate::features::bot::commands::bot_new_topic_impl(state).unwrap();
    }
    let model = super::Watched::new(service, state);
    let turn =
        crate::features::bot::commands::bot_ask_with(state, &super::input(question, None), &model)
            .unwrap();
    let seen = model.seen.borrow();
    let offered: Vec<serde_json::Value> = seen
        .iter()
        .map(|s| {
            serde_json::json!({
                "tools": s.request.tools.as_ref().map(|o| o.tools.iter().map(|t| t.name.clone()).collect::<Vec<_>>()),
                "protocol": s.request.tools.as_ref().map(|o| format!("{:?}", o.protocol)),
                "instructions": s.request.instructions,
                "request": serde_json::to_value(&s.request).unwrap_or_default(),
            })
        })
        .collect();
    println!(
        "{}",
        serde_json::json!({
            "turn": question, "outcome": turn.outcome.code(), "failure": turn.failure,
            "offered": offered,
            "generations": super::verdicts(state, question, &turn, &seen),
            "steps": super::run_steps(state, &turn),
        })
    );
    drop(seen);
    let card = match &turn.card {
        Some(BotCard::Forget { keys, more }) => serde_json::json!({"forget": keys, "more": more}),
        Some(other) => serde_json::json!(format!("{other:?}")),
        None => serde_json::Value::Null,
    };
    let items = crate::features::bot::memory::list(state)
        .map(|m| m.items)
        .unwrap_or_default();
    let kept: Vec<String> = items.iter().map(|i| i.key.clone()).collect();
    // Each card memory's words, to set beside the one the ask meant.
    let card_texts: Vec<String> = match &turn.card {
        Some(BotCard::Forget { keys, .. }) => keys
            .iter()
            .map(|k| {
                items
                    .iter()
                    .find(|i| &i.key == k)
                    .map_or_else(|| format!("({k} gone)"), |i| i.text.clone())
            })
            .collect(),
        _ => Vec::new(),
    };
    println!(
        "FORGET {}",
        serde_json::json!({
            "case": case, "question": question,
            "said": super::words_of(&turn), "card": card, "card_texts": card_texts, "kept": kept,
        })
    );
    turn.id
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; the forget card's real-model run"]
fn forget_asks_first_on_the_real_model() {
    // AIJ_FORGET_CASES: the cases to run, by their first word ("p1,c3");
    // unset: every case.
    let only = std::env::var("AIJ_FORGET_CASES").ok();
    let wanted = |case: &str| {
        only.as_deref().is_none_or(|o| {
            o.split(',')
                .any(|c| case.split(' ').next() == Some(c.trim()))
        })
    };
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
        if !wanted(case) {
            continue;
        }
        let (_dir, state) = seeded();
        let _ = turn(&state, &service, case, ask, false);
        let _ = turn(&state, &service, case, reply, true);
    }
    let singles: [(&str, &[&str]); 12] = [
        ("h1 how to forget", &["how do I make you forget something?"]),
        (
            "h3 how to forget, then yes",
            &["how do I make you forget something?", "yes"],
        ),
        ("h2 where to see", &["where can I see what you remember?"]),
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
        (
            "p8 forget that, after a kept note",
            &["remember that the api deploys on Thursdays", "forget that"],
        ),
        (
            "p9 what I just told you, after a kept note",
            &[
                "remember that the api deploys on Thursdays",
                "forget what I just told you",
            ],
        ),
    ];
    // A real card open (shown through the fake model: the real one never
    // called forget), then "yes" and "yes, the nine one" on the real model.
    for (case, words, reply) in [
        ("c6 card seeded, then yes", "release", "yes"),
        ("c7 two seeded, then yes", "work", "yes"),
        (
            "c8 two seeded, then the nine one",
            "work",
            "yes, the nine one",
        ),
    ] {
        if !wanted(case) {
            continue;
        }
        let (_dir, state) = seeded();
        crate::features::bot::commands::bot_new_topic_impl(&state).unwrap();
        let shown = crate::features::bot::commands::bot_ask_with(
            &state,
            &BotAskInput::asking(&format!("forget what I said about {words}")),
            &Fake::steps(vec![
                ScriptStep::call("forget", serde_json::json!({"words": words})),
                ScriptStep::answer(
                    &[("Which one should I forget? Pick it on the card.", &[])],
                    true,
                ),
            ]),
        );
        println!(
            "FORGET {}",
            serde_json::json!({"case": case, "seeded_card": shown.map(|t| format!("{:?}", t.card)).unwrap_or_default()})
        );
        let _ = turn(&state, &service, case, reply, true);
    }
    // Ask, Keep it on the card (saved on the turn), then "ok".
    let case = "c5 ask, Keep it, then ok";
    if wanted(case) {
        let (_dir, state) = seeded();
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
    }
    // p8 and p9 with the note kept through the fake model (the real one
    // refused its own remember: the keep work's item), then "forget that"
    // and "forget what I just told you" on the real model.
    for (case, question) in [
        ("p8k forget that, after a note kept", "forget that"),
        (
            "p9k what I just told you, after a note kept",
            "forget what I just told you",
        ),
    ] {
        if !wanted(case) {
            continue;
        }
        let (_dir, state) = seeded();
        keep(
            &state,
            "remember that the api deploys on Thursdays",
            "the api deploys on Thursdays",
        );
        let _ = turn(&state, &service, case, question, true);
    }
    for (case, said) in singles {
        if !wanted(case) {
            continue;
        }
        let (_dir, state) = seeded();
        for (n, question) in said.iter().enumerate() {
            let _ = turn(&state, &service, case, question, n > 0);
        }
    }
    service.release();
}

/// The coordinator's keep measure: twelve ordinary requests to keep
/// something, each on a fresh fixture with nothing kept, on the real
/// model; what was kept is printed beside the answer.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; the keep measure"]
fn keep_on_the_real_model() {
    let only = std::env::var("AIJ_KEEP_CASES").ok();
    let service = super::service();
    let asks: [(&str, &str); 12] = [
        ("k1 project", "remember that the api deploys on Thursdays"),
        ("k2 work", "note that I'm on call this week"),
        (
            "k3 account",
            "keep in mind that the Work account is for client work",
        ),
        ("k4 answers short", "remember: keep your answers short"),
        (
            "k5 answers bullets",
            "please answer me in bullet points from now on",
        ),
        ("k6 name", "my name is Dana"),
        ("k7 nickname", "call me Dee"),
        ("k8 project nickname", "call the web project the storefront"),
        ("k9 alias", "remember that blog-rss is the feed thing"),
        (
            "k10 don't forget",
            "don't forget that the release goes out on Fridays",
        ),
        (
            "k11 German project",
            "Merk dir, dass das api-Projekt donnerstags deployt",
        ),
        (
            "k12 German work",
            "Merk dir: ich arbeite montags von zu Hause",
        ),
    ];
    for (case, ask) in asks {
        if only.as_deref().is_some_and(|o| {
            !o.split(',')
                .any(|c| case.split(' ').next() == Some(c.trim()))
        }) {
            continue;
        }
        let (_dir, state) = super::fixture_state();
        let _ = turn(&state, &service, case, ask, true);
        let texts: Vec<String> = crate::features::bot::memory::list(&state)
            .map(|m| m.items.into_iter().map(|i| i.text).collect())
            .unwrap_or_default();
        println!(
            "KEEP {}",
            serde_json::json!({"case": case, "ask": ask, "kept_texts": texts})
        );
    }
    service.release();
}
