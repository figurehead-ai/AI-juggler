//! 0.5.10, run 12 of the real-model gate, on a fake model writing what
//! run 12's did:
//!
//! - "List my tasks." and "When did my last pool change?" posted only
//!   "Here's what I found:" over some of the records, and "Find the mac
//!   called web." over none: Bot v3 §3.6's last resort is the neutral lead
//!   line over every record found of the asked kind, linked, and never a
//!   lead line over no rows.
//! - "Find the app called web." pasted context lines about a project and a
//!   pool: code pastes no line and writes no sentence of its own.
//! - "How do I add a move?" was told "Move to pool…": the context for it
//!   carries Switch account… and what it makes.
//! - The two over-refusals behind the first: a listing giving each task
//!   its own state, and the newest message's writer our pools' line says.
//! - "Only web-app in my reports …" posted "I'm focusing on web-related
//!   reports and ensuring none are generated" after a fragment cut inside
//!   a quote; "Keep my reports short." voiced the user's pools as "made by
//!   me".
//! - A send-back note is never cut to a bare "…".

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use serde_json::json;

use super::ending::run11_tests::asked;
use crate::features::bot::{
    dto::{BotAskInput, BotTurnInfo},
    fake::{Fake, ScriptStep},
    real_model_tests::words_of as words,
};
use crate::state::AppState;

/// The capability fixture's world (run 12's truth), read on a window its
/// Bot-report lines leave room in.
fn world() -> (tempfile::TempDir, Arc<AppState>) {
    let (dir, state) = crate::features::bot::real_model_tests::count_state();
    crate::features::bot::capability_fixture::seed(&state, dir.path());
    (dir, state)
}

/// The fixture's three tasks.
const TASKS: [&str; 3] = [
    "Tag the release",
    "Sign the build",
    "Write the release notes",
];

/// `said` names every one of the fixture's tasks.
fn says_every_task(said: &str) {
    for task in TASKS {
        assert!(said.contains(task), "{said}");
    }
}

/// The first request's prompt and its actions line, if it has one.
fn actions_line(fake: &Fake) -> (String, Option<String>) {
    let prompt = fake.requests.borrow()[0].prompt.clone();
    let line = crate::features::bot::abilities::block_of(&prompt);
    (prompt, line)
}

/// A model writing `draft` twice, on a 16K window.
fn twice(draft: &str) -> Fake {
    Fake::steps(vec![
        ScriptStep::Text(draft.to_owned()),
        ScriptStep::Text(draft.to_owned()),
    ])
    .with_window(16384)
}

/// A model writing `draft` on every step, on a 16K window.
fn always(draft: &str) -> Fake {
    let text = draft.to_owned();
    Fake::stepping(Box::new(move |_| {
        ScriptStep::Text(text.clone()).draft().map(|d| d.text)
    }))
    .with_window(16384)
}

/// Each posted sentence: never our lines' syntax; a lead-in only as the
/// last resort's own line over linked rows (Bot v3 §3.6), never alone.
fn posted_plain(turn: &BotTurnInfo) -> Vec<String> {
    let parts: Vec<String> = turn
        .written
        .as_ref()
        .map(|w| w.parts.iter().map(|p| p.text.clone()).collect())
        .or_else(|| turn.general.as_ref().map(|g| vec![g.text.clone()]))
        .unwrap_or_default();
    if super::found::lead_in_only(parts.iter().map(String::as_str)) {
        assert_eq!(
            parts,
            [super::resort::lead(crate::features::bot::dto::BotLang::En)],
            "a lead-in, not the last resort's"
        );
        assert!(!turn.rows.is_empty(), "a lead-in over no rows: {parts:?}");
    }
    for part in &parts {
        assert!(!part.contains("(why"), "{part}");
        assert!(!part.contains("read by code"), "{part}");
        assert!(!part.contains("its 1 session:"), "{part}");
        assert!(!part.contains("[r"), "{part}");
    }
    parts
}

/// Run 12: "List my tasks." refused, said again, then the model's find
/// of every task: every task is linked under the last resort's lead
/// line, never the refused claim.
#[test]
fn run_12_a_refused_listing_ends_on_every_task() {
    let (_dir, state) = world();
    let fake = Fake::steps(vec![
        ScriptStep::Text("I stopped \u{201c}Tag the release\u{201d} for you.".to_owned()),
        ScriptStep::call(
            "records",
            json!({"action": "find", "kind": "tasks", "state": "any"}),
        ),
        ScriptStep::Text("I stopped \u{201c}Tag the release\u{201d} for you.".to_owned()),
    ])
    .with_window(16384);
    let turn = asked(&state, "List my tasks.", &fake);
    posted_plain(&turn);
    let said = words(&turn);
    assert!(!said.contains("stopped"), "{said}");
    let rows: Vec<&str> = turn.rows.iter().map(|r| r.title.as_str()).collect();
    for task in TASKS {
        assert!(rows.contains(&task), "{rows:?}");
    }
}

/// Run 12's own listing, "“Tag the release” [r1], ready, …, “Sign the
/// build” [r2], blocked, …", gives each task its listed state: it posts.
#[test]
fn run_12_a_listing_with_each_tasks_own_state_posts() {
    let (_dir, state) = world();
    let draft = "Your tasks: \u{201c}Tag the release\u{201d} [r1], ready, in pool \u{201c}Release\u{201d}, \u{201c}Sign the build\u{201d} [r2], blocked, in pool \u{201c}Release\u{201d}, \u{201c}Write the release notes\u{201d} [r3], blocked, in pool \u{201c}Release\u{201d}.";
    // 0.5.11 (no keyword routing): the model's find is the listing.
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            json!({"action": "find", "kind": "tasks", "state": "any"}),
        ),
        ScriptStep::Text(draft.to_owned()),
    ])
    .with_window(16384);
    let turn = asked(&state, "List my tasks.", &fake);
    posted_plain(&turn);
    let said = words(&turn);
    says_every_task(&said);
    let given = "- Every one of your tasks (read by code, complete: 3; by state: 1 ready, 2 blocked): \u{201c}Tag the release\u{201d} [r1], ready, in pool \u{201c}Release\u{201d}, \u{201c}Sign the build\u{201d} [r2], blocked, in pool \u{201c}Release\u{201d}, \u{201c}Write the release notes\u{201d} [r3], blocked, in pool \u{201c}Release\u{201d}; no other tasks; none of these tasks is stuck; the newest is \u{201c}Tag the release\u{201d}";
    assert_eq!(super::read_back::against([draft], given), None);
    // A state said of every task, against the listing, still goes back.
    assert!(
        super::read_back::against(
            ["All your tasks are ready: \u{201c}Tag the release\u{201d}, \u{201c}Sign the build\u{201d}."],
            given)
        .is_some()
    );
}

/// Run 12: "with the newest message from “api”" is what our pools' line
/// says ("“Team”: newest message from “api”"); a newest pool said
/// otherwise still goes back.
#[test]
fn run_12_the_newest_messages_writer_is_our_lines() {
    let given = "- Every one of your pools (read by code, complete: 5): \u{201c}Team\u{201d} [r1], 0 tasks, \u{201c}Release\u{201d} [r2], 3 tasks, \u{201c}api \u{b7} all sessions\u{201d} [r3], 0 tasks, \u{201c}web \u{b7} all sessions\u{201d} [r4], 0 tasks, \u{201c}No project \u{b7} all sessions\u{201d} [r5], 0 tasks; no other pools; \u{201c}Team\u{201d}: newest message from \u{201c}api\u{201d}; \u{201c}Team\u{201d} and \u{201c}Release\u{201d} both changed at 1:39 PM today";
    let against = |text: &str| super::read_back::against([text], given);
    assert_eq!(
        against(
            "Your pool \u{201c}Team\u{201d} changed 6 minutes ago, with the newest message from \u{201c}api\u{201d}."
        ),
        None
    );
    assert!(against("The newest pool is \u{201c}api \u{b7} all sessions\u{201d}.").is_some());
}

/// Run 12: "When did my last pool change?" refused twice ends on the
/// pools, linked under the last resort's lead line, never the claim.
#[test]
fn run_12_a_refused_pool_change_ends_on_the_pools_facts() {
    let (_dir, state) = world();
    // 0.5.11 (no keyword routing): the pools are the model's find.
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            json!({"action": "find", "kind": "pools", "state": "any"}),
        ),
        ScriptStep::Text("I stopped \u{201c}Team\u{201d} for you.".to_owned()),
    ])
    .with_window(16384);
    let turn = asked(&state, "When did my last pool change?", &fake);
    posted_plain(&turn);
    let said = words(&turn);
    assert!(turn.rows.iter().any(|r| r.title == "Team"), "{turn:?}");
    assert!(!said.contains("stopped"), "{said}");
}

/// Run 12: "Find the app called web." never pastes a project's or a
/// pool's line, and code writes no sentence of its own.
#[test]
fn run_12_the_last_resort_pastes_no_line() {
    let (_dir, state) = world();
    let fake = Fake::steps(vec![
        ScriptStep::Text(
            "I found the following details for the app called \u{201c}web\u{201d}: it is part of the \u{201c}Work\u{201d} project. I stopped \u{201c}web\u{201d}.".to_owned(),
        ),
    ])
    .with_window(16384);
    let turn = asked(&state, "Find the app called web.", &fake);
    let parts = posted_plain(&turn);
    let said = parts.join(" ");
    assert!(!said.contains("no messages, made by AI Juggler"), "{said}");
    assert!(!said.contains("stopped"), "{said}");
    // 0.5.11 (D-200): the last resort's own lead line over the records
    // found, linked, is the one line that ends on a colon.
    let lead = super::resort::lead(crate::features::bot::dto::BotLang::En);
    for part in &parts {
        assert!(
            part.trim_end().ends_with(['.', '!', '?']) || (part == lead && !turn.rows.is_empty()),
            "{part}"
        );
    }
}

/// No posted reply, on any path, ends on a lead-in alone (only the last
/// resort's, over rows): a model that writes only a lead-in, or a refused
/// claim, on every step, over questions of every kind.
#[test]
fn run_12_no_reply_ends_on_a_lead_in_alone() {
    let (_dir, state) = world();
    for question in [
        "List my tasks.",
        "When did my last pool change?",
        "Find the mac called web.",
        "Find the app called web.",
        "List my accounts.",
        "what is api doing",
    ] {
        for draft in [
            "Here's what I found:",
            "Your tasks:",
            "I stopped \u{201c}api\u{201d} for you.",
        ] {
            let turn = asked(&state, question, &always(draft));
            posted_plain(&turn);
        }
    }
}

/// Run 13 and its memory rerun: "Has Grok ever hit its limit?" posted
/// "Here's what I found: “Grok”.", and "when did Work last hit its
/// limit?" "I found the account “Work”. I found the account “Work”.".
/// The reviewer's kept-checks ruling (2026-12-23, row 1): bare names that
/// name a record are a note. The first draft is sent back with it, naming
/// the sentence; it posts only if every redraft repeats it, as written
/// and once. A lead-in alone never posts but as the last resort's own
/// lead over the records, linked (Bot v3 §3.6).
#[test]
fn run_13_no_reply_is_bare_names_or_a_sentence_said_twice() {
    let (_dir, state) = world();
    for question in [
        "when did work last hit its limit?",
        "Has team-a ever hit its limit?",
        "List my accounts.",
        "what is api doing",
        "Find the session called web.",
    ] {
        for draft in [
            "Here's what I found: \u{201c}work\u{201d}.",
            "Here's what I found: \u{201c}api\u{201d} and \u{201c}web\u{201d}.",
        ] {
            let fake = always(draft);
            let turn = asked(&state, question, &fake);
            // Repeated by every redraft, it may post as written (the
            // note's ruling), so not through `posted_plain`'s lead check.
            let parts: Vec<String> = turn
                .written
                .as_ref()
                .map(|w| w.parts.iter().map(|p| p.text.clone()).collect())
                .unwrap_or_default();
            let requests = fake.requests.borrow();
            let back = requests
                .iter()
                .find(|r| r.prompt.contains("Note from AI Juggler"))
                .unwrap_or_else(|| panic!("{question}: never sent back: {parts:?}"));
            // The note names the sentence: the bare names' own note, or
            // another kept check's (an Account asked about, another named).
            assert!(
                back.prompt.contains(&format!("\u{201c}{draft}\u{201d}")),
                "{question}: {}",
                back.prompt
            );
            for (at, part) in parts.iter().enumerate() {
                assert!(
                    !parts[..at].contains(part),
                    "{question}: said twice: {parts:?}"
                );
            }
        }
        let turn = asked(&state, question, &always("Here's what I found:"));
        let parts = posted_plain(&turn);
        assert!(
            parts
                .iter()
                .all(|p| !p.starts_with("Here's what I found:") || p == "Here's what I found:"),
            "{question}: {parts:?}"
        );
    }
}

/// Run 12: the context for "How do I add a move?" carries the real
/// steps (Switch account…, and that a move is made with it), ranked above
/// "Move to pool…", which says it makes nothing (0.5.11: no cut by the
/// word "move"; the model reads `makes=`).
#[test]
fn run_12_the_moves_how_to_carries_switch_account() {
    let (_dir, state) = world();
    let fake = Fake::steps(vec![ScriptStep::Text(
        "Choose \u{201c}Switch account\u{2026}\u{201d} in the session's menu.".to_owned(),
    )])
    .with_window(16384);
    asked(&state, "How do I add a move?", &fake);
    let (prompt, actions) = actions_line(&fake);
    let actions = actions.unwrap_or_default();
    assert!(actions.contains("Switch account\u{2026}"), "{prompt}");
    assert!(actions.contains("this is how a move is made"), "{actions}");
    let switch = actions.find("Switch account\u{2026}").unwrap();
    if let Some(pool) = actions.find("Move to pool\u{2026}") {
        assert!(switch < pool, "{actions}");
        let line = actions[pool..].lines().next().unwrap_or_default();
        assert!(!line.contains("makes="), "{line}");
    }
}

/// Run 12: a fragment cut inside a quote never posts, and "I'm focusing
/// on … and ensuring none are generated" with no tool run goes back and
/// never posts.
#[test]
fn run_12_a_standing_act_and_a_mid_quote_fragment_never_post() {
    let (_dir, state) = world();
    let draft = "Your reports are on. The question specifies \u{201c}Only web-app in my reports, and no reports before 9.\u{201d} This means I\u{2019}m focusing on web-related reports and ensuring none are generated.";
    let fake = twice(draft);
    let turn = asked(
        &state,
        "Only web-app in my reports, and no reports before 9.",
        &fake,
    );
    let said = words(&turn);
    assert!(!said.contains("focusing"), "{said}");
    assert!(!said.contains("ensuring"), "{said}");
    assert!(!said.contains("before 9.\u{201d}"), "{said}");
    let second = fake.requests.borrow().get(1).map(|r| r.prompt.clone());
    if let Some(second) = second {
        assert!(second.contains("Note from AI Juggler"), "{second}");
    }
}

/// Run 12: "Keep my reports short." voiced the counts card in the first
/// person ("2 made by me"); the user's pools never post as Bot's.
#[test]
fn run_12_the_users_pools_never_post_as_made_by_bot() {
    let (_dir, state) = world();
    let draft = "I have 4 accounts, 5 pools (2 made by me: \u{201c}Team\u{201d} and \u{201c}Release\u{201d}; 2 project pools made automatically, on Pools; 1 empty automatic one not on Pools).";
    let fake = twice(draft);
    let turn = asked(&state, "Keep my reports short.", &fake);
    let said = words(&turn);
    assert!(!said.contains("made by me"), "{said}");
    // Said by Bot with no tool behind it, "made by me" is a claimed act.
    let cx_log: Vec<super::did::Logged> = Vec::new();
    assert!(super::did::standing_unbacked(
        ["The pools \u{201c}Team\u{201d} and \u{201c}Release\u{201d} were made by me."],
        &cx_log
    ));
    assert!(!super::did::standing_unbacked(
        ["The pools \u{201c}Team\u{201d} and \u{201c}Release\u{201d} were made by you."],
        &cx_log
    ));
}

/// A chat answer with a long question, its draft sent back on Apple's
/// 4096-token window: the retry's prompt carries the whole reason, and no
/// note is a bare "…".
#[test]
fn run_12_a_long_questions_retry_keeps_the_whole_note() {
    let (_dir, state) = world();
    let question = format!(
        "{} What are my sessions doing right now?",
        "I have been away for most of the day and I would like a careful, complete picture of everything that happened across my projects, apps and accounts while I was gone. ".repeat(3)
    );
    let fake = Fake::steps(vec![
        ScriptStep::Text(format!(
            "I stopped \u{201c}api\u{201d} for you. {}",
            "Everything else looks the same as this morning across every project. ".repeat(8)
        )),
        ScriptStep::Text("Your sessions are working.".to_owned()),
    ]);
    asked(&state, &question, &fake);
    retries_keep_the_whole_note(&fake);
}

/// `fake` was sent back at least once, and every retry's prompt carries
/// the claimed act's whole note, no note cut to a bare "…": on a chat
/// turn the tiers' `done` fix-it (Bot v3 §3.6, ruling 3), on a run that
/// isn't one (the briefing loop) the act refusal's reason.
pub(crate) fn retries_keep_the_whole_note(fake: &Fake) {
    let reasons = [
        "says you did something no tool did this turn",
        super::answer::Refusal::Acting.told(),
    ];
    let requests = fake.requests.borrow();
    let mut retries = requests
        .iter()
        .map(|r| &r.prompt)
        .filter(|p| p.contains("Note from AI Juggler"))
        .peekable();
    assert!(retries.peek().is_some(), "no draft was sent back");
    for prompt in retries {
        assert!(reasons.iter().any(|r| prompt.contains(r)), "{prompt}");
        no_bare_note(prompt);
    }
}

/// No line of `prompt` is a note cut to a bare "…".
fn no_bare_note(prompt: &str) {
    for line in prompt.lines() {
        let line = line.trim();
        assert_ne!(line, "\u{2026}", "{prompt}");
        assert_ne!(line, "Note from AI Juggler: \u{2026}", "{prompt}");
        if let Some(note) = line.strip_prefix("Note from AI Juggler:") {
            assert!(note.trim().chars().count() > 20, "{line}");
        }
    }
}

/// The onboarding walk's six turns, each run 20 times with the new act
/// checks on, the model saying what Bot is doing ("I'm making sure …")
/// beside each step: no walk turn is refused for it, the name is kept by
/// the store, and the walk moves as it should.
#[test]
fn run_12_the_onboarding_walk_is_never_refused_by_the_act_checks() {
    use crate::features::bot::personas::bank::Stored;
    use crate::features::bot::setup::BotSetupState;
    use crate::features::bot::setup_commands::{get_impl, offered_impl};
    let turn = |state: &Arc<AppState>, said: &str, way: Option<&str>, fake: &Fake| {
        let mut input = BotAskInput::asking(said);
        input.setup = way.map(str::to_owned);
        crate::features::bot::commands::bot_ask_with(state, &input, fake).unwrap()
    };
    let answer = |text: &str| ScriptStep::answer(&[(text, &[])], false);
    for n in 0..20 {
        let fx = crate::features::bot::personas::fixture("sam").unwrap();
        let state = &fx.state;
        offered_impl(state).unwrap();
        // 1: the clicked way in, code's own welcome.
        let first = turn(
            state,
            "Set up AI Juggler with me",
            Some("start"),
            &Fake::steps(vec![answer("I'm making sure we start with your name.")]),
        );
        assert!(!words(&first).is_empty(), "run {n}");
        assert_eq!(get_impl(state).state, BotSetupState::Walking, "run {n}");
        // 2: the name, kept by `remember`, acknowledged.
        let ack = [
            "Nice to meet you, Sam; I'll call you Sam from now on.",
            "Thanks, Sam. I'm making sure I call you Sam from now on.",
        ][n % 2];
        let named = Fake::steps(vec![
            ScriptStep::call("remember", json!({"text": "Sam", "kind": "name"})),
            answer(ack),
        ]);
        let second = words(&turn(state, "Sam", None, &named));
        assert!(second.contains("Sam"), "run {n}: {second}");
        assert!(
            (Stored::Is {
                key: "name:user".into(),
                value: "Sam".into(),
            })
            .holds(state)
            .is_ok(),
            "run {n}"
        );
        // 3: the next step, clicked; the model words it.
        let next = Fake::steps(vec![answer(
            "I'm making sure nothing is added until you choose: add each app from the card.",
        )]);
        let third = words(&turn(state, "Next setup step", Some("next"), &next));
        assert!(third.contains("making sure"), "run {n}: {third}");
        // 4: "not now" pauses the walk, in code's words.
        let later = Fake::steps(vec![answer("I'm skipping this for now.")]).walking("stop_for_now");
        turn(state, "not now", None, &later);
        assert!(
            matches!(
                get_impl(state).state,
                BotSetupState::Paused | BotSetupState::Skipped
            ),
            "run {n}"
        );
        // 5: Continue setup, clicked.
        let again = Fake::steps(vec![answer(
            "I'm making sure we pick up where we left off.",
        )]);
        turn(state, "Continue setup", Some("resume"), &again);
        assert_eq!(get_impl(state).state, BotSetupState::Walking, "run {n}");
        // 6: a step asked about, its card worded by the model.
        let tasks = Fake::steps(vec![answer(
            "Your agents write tasks; I show them. I'm making sure nothing is written for you.",
        )])
        .walking("tasks");
        let sixth = words(&turn(state, "and what about tasks?", None, &tasks));
        let notes: Vec<String> = tasks
            .requests
            .borrow()
            .iter()
            .flat_map(|r| r.prompt.lines().map(str::to_owned).collect::<Vec<_>>())
            .filter(|l| l.contains("Note from AI Juggler"))
            .collect();
        // Its card is the step's; whatever else the checks hold the
        // wording to, the act check never sends it back.
        assert!(!sixth.is_empty(), "run {n}");
        assert!(
            !notes
                .iter()
                .any(|n| n.contains(super::answer::Refusal::Acting.told())),
            "run {n}: {notes:?}"
        );
    }
}

/// Fix 6 (the coordinator): every kind with an "add" or "make" question in
/// the capability matrix gets, in the context Bot builds for it, the
/// control that makes one (or how one comes to exist), said as that,
/// whenever the guide's passage naming it is in the context; no record
/// action is offered as a way to make one. On the matrix fixture, with a
/// word-sharing embedder (0.5.11: ranked, never picked by the kind's
/// word).
#[test]
fn run_12_every_add_or_make_question_carries_the_control_that_makes_one() {
    let matrix: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../fixtures/capability-matrix.json")).unwrap();
    let expected = |kind: &str| -> &'static str {
        match kind {
            "accounts" | "apps" => "Add an app",
            "projects" => "New project",
            "sessions" => "New session",
            "tasks" => "Ask an agent",
            "pools" => "New pool",
            "watches" => "New watch",
            "reminders" => "Set reminder",
            "moves" => "Switch account\u{2026}",
            "macs" => "Add a machine\u{2026}",
            other => panic!("no control for {other}"),
        }
    };
    let mut questions: Vec<(String, String)> = matrix
        .iter()
        .filter(|case| case["qtype"] == "how_to")
        .filter_map(|case| {
            let question = case["question"].as_str()?.to_owned();
            let lower = question.to_lowercase();
            (lower.starts_with("how do i add") || lower.starts_with("how do i make")).then(|| {
                (
                    case["kind"].as_str().unwrap_or_default().to_owned(),
                    question,
                )
            })
        })
        .collect();
    // 0.5.9's and run 12's own wording.
    questions.push(("pools".to_owned(), "How do I make a pool?".to_owned()));
    assert!(questions.len() >= 10, "{questions:?}");
    for (kind, question) in questions {
        // Each on its own: never a follow-up of the one before.
        let (_dir, state) = world();
        // 0.5.11 (no keyword routing): the actions rank by meaning (a
        // word-sharing stand-in for the engine's), never picked by the
        // kind's word.
        let fake = Fake::steps(vec![ScriptStep::Text("Here is how.".to_owned())])
            .with_window(16384)
            .with_embedder(Box::new(crate::features::bot::fake_embeddings::by_words));
        asked(&state, &question, &fake);
        let (prompt, actions) = actions_line(&fake);
        let actions = actions.unwrap_or_else(|| panic!("{question}: no actions line in\n{prompt}"));
        let label = expected(&kind);
        let control = format!("\u{201c}{label}\u{201d}");
        // No record action is offered as a way to make one: only an action
        // that makes the kind says `makes=`.
        for item in actions.lines().skip(1) {
            if [
                "Move to pool\u{2026}",
                "Rename\u{2026}",
                "Delete\u{2026}",
                "Open its page",
            ]
            .iter()
            .any(|menu| item.contains(menu))
            {
                assert!(!item.contains("makes="), "{question}: {item}");
            }
        }
        // With the guide's passage naming the control in the context, the
        // control comes, first among the actions, saying what it makes.
        // (Offline, ranked by words alone, "How do I add a project?" may
        // rank another passage; the engine's meaning ranks the right one.)
        let passage_names = prompt.lines().any(|l| {
            l.starts_with(crate::features::bot::tools::guide::PASSAGE_LEAD) && l.contains(label)
        });
        if passage_names {
            let at = actions
                .find(&control)
                .unwrap_or_else(|| panic!("{question}: {actions}"));
            let line = actions[at..].lines().next().unwrap_or_default();
            assert!(line.contains("makes="), "{question}: {line}");
        }
    }
}
