//! AJ-E3871 (`docs/design/bot-onboarding.md` §9): setting AI Juggler up
//! with Bot, walked as the persona bank's newcomer (Sam: installed
//! yesterday, Bot's AI on for 20 minutes, three Accounts, nothing
//! remembered) and on a first day with nothing added. Every Bot turn goes
//! through the agent loop on a fake engine (Apple's 4K window): the model
//! proposes, skips or pauses through `draft`'s setup step, reading the
//! walk's place from the core line; code checks the topic and builds the
//! card. Judged by facts (D-188): the right card, nothing added, no task
//! written, the skip kept and never re-offered, "continue setup" resumed
//! at the right topic.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use serde_json::json;

use super::dto::{BotAskInput, BotCard, BotTurnInfo};
use super::fake::{Fake, ScriptStep};
use super::setup::{BotSetupState, LINE_LEAD};
use super::setup_commands::{again_impl, get_impl, mark_impl, offered_impl, skip_impl};
use crate::state::AppState;

fn ask(state: &Arc<AppState>, question: &str, fake: &Fake) -> BotTurnInfo {
    let input = BotAskInput {
        question: question.to_owned(),
        scope: None,
        again: None,
        refs: Vec::new(),
        here: None,
        setup: None,
    };
    super::commands::bot_ask_with(state, &input, fake).unwrap()
}

/// A run that drafts setup `words`, then answers `said` (no record).
fn drafts(words: &str, said: &str) -> Fake {
    Fake::steps(vec![
        ScriptStep::call("draft", json!({"what": "setup", "words": words})),
        ScriptStep::answer(&[(said, &[])], false),
    ])
}

/// The card's topic, or none.
pub(super) fn card_topic(turn: &BotTurnInfo) -> Option<String> {
    match turn.card.as_ref()? {
        BotCard::Setup { topic, .. } => Some(topic.clone()),
        _ => None,
    }
}

/// Whether the model's first step was given the walk's core line.
fn has_line(fake: &Fake) -> bool {
    fake.requests
        .borrow()
        .first()
        .unwrap()
        .prompt
        .contains(LINE_LEAD)
}

/// The walk's core line as the model was given it on its first step.
fn line_given(fake: &Fake) -> String {
    let requests = fake.requests.borrow();
    let prompt = &requests.first().unwrap().prompt;
    prompt
        .lines()
        .find(|l| l.starts_with(LINE_LEAD))
        .unwrap_or_else(|| panic!("no setup line in:\n{prompt}"))
        .to_owned()
}

/// What the user has: Apps, Accounts, tasks, pools (nothing is added by
/// the walk).
fn holdings(state: &Arc<AppState>) -> (usize, usize, usize, usize) {
    let world = super::world::gather(state).unwrap();
    (
        super::world::app_rows(state).len(),
        world.accounts.len(),
        world.tasks.len(),
        world.pools.len(),
    )
}

/// Sam on day one: "set me up" goes through the loop; with no walk under
/// way the model is given no line, and `start` proposes the first topic;
/// the card is the name's (nothing to click: done once asked); the walk
/// is under way, kept as Sam's own memory (shown in What Bot remembers,
/// forgettable); nothing is added.
#[test]
fn the_newcomer_starts_the_walk_through_the_loop() {
    let fx = super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    let before = holdings(state);
    let fake = drafts("start", "Happy to. First, what should I call you?");
    let turn = ask(state, "can you help me set this up", &fake);
    assert_eq!(
        fake.calls.get(),
        2,
        "the draft and the answer: two model steps"
    );
    assert!(!has_line(&fake), "no walk under way: no line");
    assert_eq!(card_topic(&turn).as_deref(), Some("name"), "{turn:?}");
    let view = get_impl(state);
    assert_eq!(view.state, BotSetupState::Walking);
    assert_eq!(view.next.as_deref(), Some("apps"));
    assert_eq!(holdings(state), before, "nothing added, no task written");
    let kept = super::memory::list(state).unwrap();
    let walk = kept
        .items
        .iter()
        .find(|m| m.key == super::setup::KEY)
        .unwrap();
    assert!(
        walk.text.contains("setting AI Juggler up with me"),
        "{}",
        walk.text
    );
    assert!(super::memory::forgettable(super::setup::KEY));
}

/// Topic 0 (§4): the name is kept by `remember`, and from then on the
/// walk's next topic is "What you use" (a known answer isn't asked
/// again).
#[test]
fn a_kept_name_moves_the_walk_to_what_you_use() {
    let fx = super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    ask(
        state,
        "set me up",
        &drafts("start", "What should I call you?"),
    );
    let named = Fake::steps(vec![
        ScriptStep::call("remember", json!({"text": "Sam", "kind": "name"})),
        ScriptStep::answer(&[("I'll call you Sam from now on.", &[])], false),
    ]);
    ask(state, "Sam", &named);
    assert_eq!(get_impl(state).next.as_deref(), Some("apps"));
    let next = drafts("apps", "Which AI apps do you use?");
    let turn = ask(state, "next setup step", &next);
    assert!(
        line_given(&next).contains("next \u{201c}What you use\u{201d} (id apps, 1 of 8)"),
        "{}",
        line_given(&next)
    );
    assert_eq!(card_topic(&turn).as_deref(), Some("apps"));
}

/// The design's walk "skip at topic 2, then continue setup a day later":
/// "not now" is read by the model as skip; the walk is skipped and kept;
/// it is never offered again by itself (the offer leaves it as it is);
/// "continue setup" gives the model the right topic, and the walk resumes
/// there with what was done kept.
#[test]
fn a_skip_at_adding_apps_is_kept_and_continue_resumes_there() {
    let fx = super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    ask(
        state,
        "set me up",
        &drafts("start", "What should I call you?"),
    );
    ask(state, "Sam", &drafts("start", "Which AI apps do you use?"));
    ask(state, "ok", &drafts("add", "Next, adding your apps."));
    let skip = drafts("skip", "No problem, I've stopped here.");
    let turn = ask(state, "not now", &skip);
    assert_eq!(turn.card, None, "a skip shows no card");
    assert_eq!(get_impl(state).state, BotSetupState::Skipped);
    assert_eq!(
        offered_impl(state).unwrap().state,
        BotSetupState::Skipped,
        "never re-offered"
    );
    let resume = drafts(
        "continue",
        "Picking up where we left off: adding your apps.",
    );
    let turn = ask(state, "continue setup", &resume);
    assert!(!has_line(&resume), "a skipped walk costs no call its line");
    assert_eq!(
        card_topic(&turn).as_deref(),
        Some("add"),
        "resumed at the topic it stopped at"
    );
    let view = get_impl(state);
    assert_eq!(view.state, BotSetupState::Walking);
    assert_eq!(view.done, ["name", "apps"]);
}

/// Per topic, not all or nothing (§5): "skip pools" skips pools alone and
/// the card shows the next topic, reports.
#[test]
fn skipping_pools_shows_reports() {
    let fx = super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    for id in ["name", "apps", "add", "permissions", "keep_running"] {
        mark_impl(state, id, "done").unwrap();
    }
    let turn = ask(
        state,
        "skip pools",
        &drafts("skip pools", "Skipped pools. Next, reports."),
    );
    assert_eq!(card_topic(&turn).as_deref(), Some("reports"));
    let view = get_impl(state);
    assert_eq!(view.skipped, ["pools"]);
    assert_eq!(view.next.as_deref(), Some("reports"));
    assert_eq!(view.state, BotSetupState::Walking);
}

/// Tasks are explained, never created (the maintainer's ruling): the
/// tasks card shows; no task is written.
#[test]
fn tasks_are_explained_and_none_is_written() {
    let fx = super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    let before = holdings(state);
    let turn = ask(
        state,
        "and tasks?",
        &drafts(
            "tasks",
            "Your agents write tasks; AI Juggler shows and tracks them.",
        ),
    );
    assert_eq!(card_topic(&turn).as_deref(), Some("tasks"));
    assert_eq!(holdings(state), before);
}

/// A first day with nothing added: a pool's card is disabled with its
/// reason and fix (D-127 amended), never hidden.
#[test]
fn pools_with_no_project_show_disabled_with_the_fix() {
    let (_dir, state) = super::tests::state();
    let turn = ask(
        &state,
        "can I set up a pool",
        &drafts("pools", "Pools let sessions work as a team."),
    );
    let Some(BotCard::Setup {
        topic,
        blocked,
        number,
        of,
        ..
    }) = turn.card.as_ref()
    else {
        panic!("{turn:?}");
    };
    assert_eq!((topic.as_str(), *number, *of), ("pools", 5, 8));
    assert!(blocked.as_deref().unwrap().contains("project first"));
}

/// A topic that isn't one (the model's own word) is refused to the model;
/// no card is shown and the walk isn't touched.
#[test]
fn a_made_up_topic_is_refused() {
    let (_dir, state) = super::tests::state();
    let fake = drafts("failover", "Let's look at failover.");
    let turn = ask(&state, "set up failover", &fake);
    assert_eq!(turn.card, None);
    assert_eq!(get_impl(&state).state, BotSetupState::None);
}

/// The offer (§5, §10): kept once shown, so it is offered once either
/// way; Not now skips; Set up again forgets the walk, every version, and
/// the clicks name only real topics.
#[test]
fn the_offer_is_once_and_set_up_again_starts_over() {
    let (_dir, state) = super::tests::state();
    assert_eq!(get_impl(&state).state, BotSetupState::None);
    assert_eq!(offered_impl(&state).unwrap().state, BotSetupState::Offered);
    assert_eq!(offered_impl(&state).unwrap().state, BotSetupState::Offered);
    assert_eq!(skip_impl(&state).unwrap().state, BotSetupState::Skipped);
    assert_eq!(offered_impl(&state).unwrap().state, BotSetupState::Skipped);
    assert!(mark_impl(&state, "failover", "done").is_err());
    assert!(mark_impl(&state, "pools", "maybe").is_err());
    let view = mark_impl(&state, "pools", "skip").unwrap();
    assert_eq!(view.skipped, ["pools"]);
    assert_eq!(again_impl(&state).unwrap().state, BotSetupState::None);
    assert_eq!(get_impl(&state).state, BotSetupState::None);
}

/// The walk's line is on every call while it is under way, an aside
/// turn's too ("later" may read as one), and nowhere once it is paused or
/// done.
#[test]
fn the_walks_line_is_given_until_it_is_done() {
    let (_dir, state) = super::tests::state();
    ask(
        &state,
        "set me up",
        &drafts("start", "What should I call you?"),
    );
    let fake = drafts("later", "Sure, any time.");
    ask(&state, "later", &fake);
    assert!(
        line_given(&fake).contains("id apps, 1 of 8"),
        "{}",
        line_given(&fake)
    );
    assert_eq!(get_impl(&state).state, BotSetupState::Paused);
    for t in &super::setup::TOPICS {
        mark_impl(&state, t.id, "done").unwrap();
    }
    assert_eq!(
        get_impl(&state).state,
        BotSetupState::Paused,
        "a paused walk stays paused"
    );
    let finish = drafts("tour", "That's everything.");
    ask(&state, "continue setup", &finish);
    assert_eq!(get_impl(&state).state, BotSetupState::Done);
    let after = Fake::steps(vec![ScriptStep::answer(&[("Hello!", &[])], false)]);
    ask(&state, "hello", &after);
    let requests = after.requests.borrow();
    assert!(!requests[0].prompt.contains(LINE_LEAD));
}

/// While the walk is under way the model is given its place, and a step
/// it proposes by id shows that topic's card.
#[test]
fn under_way_the_model_is_given_the_walks_place() {
    let fx = super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    ask(
        state,
        "set me up",
        &drafts("start", "What should I call you?"),
    );
    mark_impl(state, "add", "done").unwrap();
    let next = drafts("permissions", "Next, permissions.");
    let turn = ask(state, "what next", &next);
    let line = line_given(&next);
    assert!(
        line.contains("done: What to call you, Adding your apps"),
        "{line}"
    );
    assert!(
        line.contains("next \u{201c}What you use\u{201d} (id apps, 1 of 8)"),
        "{line}"
    );
    assert_eq!(card_topic(&turn).as_deref(), Some("permissions"));
}

/// AJ-E3888 (the coordinator's ruling: a walk of confirmed steps never
/// rests on the small model's luck): a setup way in the user clicked is
/// taken by code before the model's first step; the model only words the
/// card, from the step's facts. Typed words are never read this way.
#[test]
fn a_clicked_way_in_is_taken_by_code_and_worded_by_the_model() {
    let fx = super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    offered_impl(state).unwrap();
    let before = holdings(state);
    let clicked = |words: &str, way: &str, fake: &Fake| {
        let input = BotAskInput {
            question: words.to_owned(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here: None,
            setup: Some(way.to_owned()),
        };
        super::commands::bot_ask_with(state, &input, fake).unwrap()
    };
    let words = Fake::steps(vec![ScriptStep::answer(
        &[("Happy to. First, what should I call you?", &[])],
        false,
    )]);
    let turn = clicked("Set up AI Juggler with me", "start", &words);
    assert_eq!(words.calls.get(), 1, "the model only words it");
    assert_eq!(card_topic(&turn).as_deref(), Some("name"), "{turn:?}");
    assert_eq!(get_impl(state).state, BotSetupState::Walking);
    let prompt = words.requests.borrow()[0].prompt.clone();
    assert!(prompt.contains("on the card under your answer"), "{prompt}");
    assert!(!prompt.contains(super::setup::IDLE_LEAD), "{prompt}");
    // Paused, then Continue setup: it picks up at the step it stopped at.
    ask(
        state,
        "Sam",
        &Fake::steps(vec![
            ScriptStep::call("remember", json!({"text": "Sam", "kind": "name"})),
            ScriptStep::answer(&[("I'll call you Sam from now on.", &[])], false),
        ]),
    );
    ask(state, "not now", &drafts("later", "Sure, later."));
    assert_eq!(get_impl(state).state, BotSetupState::Paused);
    let again = Fake::steps(vec![ScriptStep::answer(
        &[("Next: which AI apps you use.", &[])],
        false,
    )]);
    let turn = clicked("Continue setup", "resume", &again);
    assert_eq!(card_topic(&turn).as_deref(), Some("apps"), "{turn:?}");
    assert_eq!(get_impl(state).state, BotSetupState::Walking);
    // The same words typed are the model's to read: nothing is taken.
    let typed = Fake::steps(vec![ScriptStep::answer(&[("Sure.", &[])], false)]);
    let turn = ask(state, "Next setup step", &typed);
    assert_eq!(card_topic(&turn), None, "typed words take no step");
    assert_eq!(holdings(state), before, "nothing added");
}

/// AJ-E3888 (run 4 on the real model: "not now" was answered with the
/// user's counts, "and what about tasks?" with "You have 0 tasks."):
/// while the walk is under way, a typed turn is read for the walk by the
/// model in one guided step (an enum), and the step it chose is taken by
/// code; the loop's model only words it. A message that goes on takes
/// nothing.
#[test]
fn a_typed_turn_is_read_for_the_walk_by_the_model() {
    let fx = super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    offered_impl(state).unwrap();
    let before = holdings(state);
    ask(
        state,
        "set up with me",
        &drafts("start", "First, your name?"),
    );
    assert_eq!(get_impl(state).state, BotSetupState::Walking);
    let only_words = |said: &str| Fake::steps(vec![ScriptStep::answer(&[(said, &[])], false)]);
    // Going on: nothing taken, the loop answers.
    let on = only_words("Nice to meet you.");
    let turn = ask(state, "Sam", &on);
    assert_eq!(on.walks.borrow().len(), 1, "one walk step");
    assert_eq!(card_topic(&turn), None);
    // Asked about a step: its card, worded by the model.
    let tasks = only_words("Your agents write tasks; I show them.").walking("tasks");
    let turn = ask(state, "and what about tasks?", &tasks);
    assert_eq!(card_topic(&turn).as_deref(), Some("tasks"), "{turn:?}");
    let asked = tasks.requests.borrow()[0].prompt.clone();
    assert!(!asked.contains(LINE_LEAD), "the step is taken: {asked}");
    // Stopping for now: paused, and kept.
    let later = only_words("Sure, any time.").walking("stop_for_now");
    ask(state, "not now", &later);
    assert_eq!(get_impl(state).state, BotSetupState::Paused);
    // Not under way: no walk step at all.
    let after = only_words("8.");
    ask(state, "how many tasks", &after);
    assert!(after.walks.borrow().is_empty());
    assert_eq!(holdings(state), before, "nothing added");
}
