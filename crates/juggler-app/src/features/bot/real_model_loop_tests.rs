//! 0.5.6 (the maintainer's ruling: model reasoning on every engine,
//! Apple's included): the loop is Bot's only path, so every question is
//! asked through it on this Mac's real Apple engine, and its latency is
//! part of the gate: the time to the first step and to the answer, per
//! question. Each answer is printed as one JSON line for the walk to read
//! by hand; nothing of the user's is read (a temporary data folder).
//!
//! ```text
//! AIJ_APPLE_AI_HELPER=<built helper> cargo test --offline -p juggler-app --lib \
//!   features::bot::real_model_loop_tests -- --ignored --nocapture --test-threads=1
//! ```
//!
//! `AIJ_LOOP_ONLY="question|question"` asks just those (each a new
//! conversation, no screen); `AIJ_LOOP_SET=maintainer|questions|memory|memory_ask`
//! asks one set.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use crate::features::ai::service::Service;
use crate::features::bot::dto::{BotHere, BotOutcome, BotRef};

/// The maintainer's own four, word for word (typos kept), in order: the
/// second asked from the Bot reports feed (`here` = that screen), the
/// fourth a follow-up to the third in the same conversation.
/// `(question, here screen, follow-up)`.
pub const MAINTAINER: [(&str, Option<&str>, bool); 4] = [
    ("How many pools are there ?", None, false),
    (
        "Tell me how how is bot reports in the feed constructed what is its schedule?",
        Some("Bot reports"),
        false,
    ),
    ("Whats in your memory?", None, false),
    (
        "I meant what is in your short and long term memory of AI juggler bot?",
        None,
        true,
    ),
];

/// Remember and Forget in the user's own phrasings (the model's tools,
/// no keyword route), memory read back after each: one conversation, then
/// a new one to see the forgotten item gone.
pub const MEMORY: [(&str, Option<&str>, bool); 6] = [
    ("keep in mind that I like short answers", None, false),
    (
        "note that the staging pool is only for experiments",
        None,
        true,
    ),
    ("What's in your memory?", None, true),
    ("forget that I like short answers", None, true),
    ("don't forget I review pull requests on Fridays", None, true),
    ("What's in your memory?", None, false),
];

/// The coordinator's 19th (what needs the user, seeded like every smart
/// context section): asked from Home, where it comes in whatever the
/// words; its words alone don't bring it in, and the model may read it.
pub const FROM_HOME: [(&str, Option<&str>, bool); 1] =
    [("anything for me to look at?", Some("Home"), false)];

/// 0.5.7 (the maintainer's "talking to Bot should feel like talking to a
/// human assistant"): what Bot keeps, in three phrasings, each a new
/// conversation; asked once with nothing told (an install's first days:
/// only turn summaries) and once after two things told.
pub const MEMORY_ASK: [&str; 3] = [
    "What's in your memory?",
    "What do you remember about me?",
    "What have you learned about me?",
];

/// What the user told Bot before [`MEMORY_ASK`]'s second round.
pub const TOLD: [&str; 2] = [
    "I like short answers",
    "the staging pool is only for experiments",
];

/// The gate's first five and the counts it asks, each a new conversation.
pub const QUESTIONS: [&str; 8] = [
    "what is 3+5",
    "which model are you",
    "what are my sessions",
    "what needs me",
    "flurble wibbit quantum toaster?",
    "How many accounts are there in total?",
    "How many tasks are blocked?",
    "what time is it",
];

fn ask(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    (question, here, follow_up): (&str, Option<&str>, bool),
) -> serde_json::Value {
    let place = here.map(|screen| BotHere {
        screen: screen.to_owned(),
        ..BotHere::default()
    });
    ask_at(state, service, (question, place, follow_up))
}

/// [`ask`] from a full place (a screen's filter, the record it is about,
/// the records it shows).
fn ask_at(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    (question, here, follow_up): (&str, Option<BotHere>, bool),
) -> serde_json::Value {
    if !follow_up {
        crate::features::bot::commands::bot_new_topic_impl(state).unwrap();
    }
    let model = super::real_model_tests::Watched::new(service, state);
    let mut input = super::real_model_tests::input(question, None);
    let place = here.as_ref().map(|h| {
        serde_json::json!({"screen": h.screen, "filter": h.filter, "about": h.about.as_ref().map(|a| a.id.clone()), "visible": h.visible.len()})
    });
    input.here = here;
    let turn = crate::features::bot::commands::bot_ask_with(state, &input, &model).unwrap();
    let answer_ms = model.started.elapsed().as_millis();
    let steps = model.seen.borrow();
    // Each kept step's tool and outcome (a refusal's code).
    let outcomes: Vec<String> = turn
        .looked
        .run
        .as_deref()
        .and_then(|run| state.storage.lock().ok()?.bot_jobs().steps(run, 0, 50).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|s| format!("{}:{}", s.tool.unwrap_or_default(), s.outcome))
        .collect();
    serde_json::json!({
        "question": question,
        "here": place,
        "follow_up": follow_up,
        "outcome": turn.outcome.code(),
        "words": super::real_model_tests::words_of(&turn),
        "rows": turn.rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
        "memory": turn.memory,
        "shortcut": turn.shortcut,
        "failure": turn.failure,
        "first_step_ms": steps.first().map(|one| one.ms),
        "answer_ms": answer_ms,
        "steps": steps.iter().map(|one| serde_json::json!({"ms": one.ms, "wrote": one.written})).collect::<Vec<_>>(),
        "outcomes": outcomes,
        "answered": matches!(turn.outcome, BotOutcome::Answered | BotOutcome::General),
        // `AIJ_LOOP_DUMP=1`: the first step's words, to read what it was given.
        "sent": std::env::var_os("AIJ_LOOP_DUMP").and(steps.first()).map(|one| format!("{}\n---\n{}", one.request.instructions, one.request.prompt)),
    })
}

/// Every question through the loop on Apple's model, timed; prints one
/// JSON line each and the tally. A verdict is read by hand (the gate).
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.6's loop gate"]
fn bot_answers_through_the_loop_on_the_real_model() {
    let (_dir, state) = super::real_model_tests::count_state();
    let service = super::real_model_tests::service();
    // An engine set up, as in the app while Bot answers: Bot's Beta on
    // and Settings › AI › Models reading the engine that answers ("which
    // model are you" reads what the app says).
    super::real_model_tests::beta_on(&state.storage.lock().unwrap());
    crate::features::ai::service::share_for_test(super::real_model_tests::service());
    let only = std::env::var("AIJ_LOOP_ONLY").ok();
    let questions: Vec<(&str, Option<&str>, bool)> = match only.as_deref() {
        Some(list) => list.split('|').map(|q| (q, None, false)).collect(),
        None => {
            // `AIJ_LOOP_SET=maintainer|questions|memory` asks one set.
            let set = std::env::var("AIJ_LOOP_SET").unwrap_or_default();
            let wants = |name: &str| set.is_empty() || set == name;
            let mut all = Vec::new();
            if wants("maintainer") {
                all.extend(MAINTAINER);
            }
            if wants("questions") {
                all.extend(QUESTIONS.into_iter().map(|q| (q, None, false)));
                all.extend(FROM_HOME);
            }
            if wants("memory") {
                all.extend(MEMORY);
            }
            all
        }
    };
    let mut answered = 0;
    for question in &questions {
        let line = ask(&state, &service, *question);
        if line["answered"].as_bool() == Some(true) {
            answered += 1;
        }
        println!("loop: {line}");
    }
    service.release();
    println!(
        "loop: {answered} of {} answered (read each by hand)",
        questions.len()
    );
}

/// 0.5.7: what Bot keeps, asked as on a new install (two questions asked
/// before, so it keeps their summaries; nothing told), then again after
/// the user told it two things. One JSON line each, read by hand against
/// the bar: "you", answer first, short, no recited zeros, linked rows.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.7's memory answers"]
fn bot_says_what_it_keeps_on_the_real_model() {
    let (_dir, state) = super::real_model_tests::count_state();
    let service = super::real_model_tests::service();
    super::real_model_tests::beta_on(&state.storage.lock().unwrap());
    crate::features::ai::service::share_for_test(super::real_model_tests::service());
    for warm in [
        "what are my sessions",
        "How many accounts are there in total?",
    ] {
        println!("warm: {}", ask(&state, &service, (warm, None, false)));
    }
    for question in MEMORY_ASK {
        println!("untold: {}", ask(&state, &service, (question, None, false)));
    }
    let world = crate::features::bot::world::gather(&state).unwrap();
    for (n, words) in TOLD.iter().enumerate() {
        crate::features::bot::memory::remember(&state, &world, words, &format!("told-{n}"))
            .unwrap()
            .unwrap();
    }
    for question in MEMORY_ASK {
        println!("told: {}", ask(&state, &service, (question, None, false)));
    }
    service.release();
}

/// The real-install check (0.5.6, the coordinator's): the maintainer's
/// own questions, word for word, each asked from two screens (Home and
/// the screen it is about), on a copy of an install's data folder
/// (`AIJ_REAL_COPY`, made read-only from the install by the walker; the
/// copy is migrated, never the install). The Session page "what needs
/// me" is asked from is about the first session needing the user. Prints one JSON
/// line each; the words are read by hand beside the install's screens.
#[test]
#[ignore = "needs a copy of a real install's data, the built helper and Apple Intelligence"]
fn bot_answers_on_a_copy_of_a_real_install() {
    let Some(data) = std::env::var_os("AIJ_REAL_COPY") else {
        return;
    };
    let state = crate::test_support::bare_state(data.into());
    let service = super::real_model_tests::service();
    super::real_model_tests::beta_on(&state.storage.lock().unwrap());
    crate::features::ai::service::share_for_test(super::real_model_tests::service());
    let at = |screen: &str, filter: Option<&str>| BotHere {
        screen: screen.to_owned(),
        filter: filter.map(str::to_owned),
        ..BotHere::default()
    };
    let max = crate::features::bot::agent::given::HERE_MAX;
    let pools: Vec<BotRef> = crate::features::pools::listed_pools(&state.storage.lock().unwrap())
        .unwrap()
        .into_iter()
        .take(max)
        .map(|(pool, _)| BotRef {
            kind: crate::features::ai::tools::RefKind::Pool,
            id: pool.id,
            name: pool.name,
            at: 0,
        })
        .collect();
    // Home sends the posts it shows (`HomeFeed`), up to the cap.
    let posts: Vec<BotRef> = crate::features::feed::commands::feed_page_impl(
        &state,
        &crate::paging::PageRequest::first(max),
        &crate::features::feed::dto::FeedFiltersInfo::default(),
    )
    .map(|page| page.items)
    .unwrap_or_default()
    .into_iter()
    .take(max)
    .map(|item| BotRef {
        kind: crate::features::ai::tools::RefKind::FeedItem,
        id: item.id,
        name: item.subject,
        at: 0,
    })
    .collect();
    // The Session page a needs record is on: the first session in what
    // needs the user, as the install's own reads give it.
    let reads = crate::features::bot::tools::app_reads::AppReads::new(
        &state,
        crate::commands::now_millis(),
    );
    let needs = crate::features::bot::tools::count::needing(&reads, true);
    for row in &needs {
        println!("needs: {:?} {} {:?}", row.kind, row.title, row.state);
    }
    let session = needs
        .iter()
        .find(|row| row.kind == crate::features::bot::dto::BotRowKind::Session)
        .map(|row| row.id.clone());
    let on_session = BotHere {
        screen: "Session".to_owned(),
        about: session.map(|id| BotRef {
            kind: crate::features::ai::tools::RefKind::Session,
            id,
            name: String::new(),
            at: 0,
        }),
        ..BotHere::default()
    };
    let home = BotHere {
        visible: posts,
        ..at("Home", None)
    };
    let pools_screen = BotHere {
        visible: pools,
        ..at("Pools", None)
    };
    let [pools_q, reports_q, memory_q, meant_q] = MAINTAINER.map(|(q, _, _)| q);
    let asks: Vec<(&str, Option<BotHere>, bool)> = vec![
        (pools_q, Some(home.clone()), false),
        (pools_q, Some(pools_screen), false),
        (reports_q, Some(home.clone()), false),
        (reports_q, Some(at("Bot reports", None)), false),
        (memory_q, Some(home.clone()), false),
        (meant_q, Some(home.clone()), true),
        (memory_q, Some(at("Bot", None)), false),
        (meant_q, Some(at("Bot", None)), true),
        ("what needs me", Some(home), false),
        ("what needs me", Some(on_session), false),
    ];
    for one in asks {
        println!("loop: {}", ask_at(&state, &service, one));
    }
    // What needs the user read again after the questions, beside the
    // first read (the walk compares the two and the screens).
    let reads = crate::features::bot::tools::app_reads::AppReads::new(
        &state,
        crate::commands::now_millis(),
    );
    for row in crate::features::bot::tools::count::needing(&reads, true) {
        println!("needs after: {:?} {} {:?}", row.kind, row.title, row.state);
    }
    service.release();
}
