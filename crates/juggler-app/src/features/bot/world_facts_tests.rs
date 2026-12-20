//! 0.5.9 (AJ-E3872, the real-model gate's misses audit 212–223 and the
//! complaints audit's 66): the world model gives each node's facts by its
//! kind, citable, ranked by the question; AI Juggler's features are nodes
//! with live facts. Offline: Bot's own context, read as the model gets
//! it (a scripted model's first request), over Fixture A (the counting
//! fixture: "web" working on branch "main", "api" waiting on the user, the
//! "Release" pool's three tasks and the "Team" pool) and the persona
//! fixtures. Fixtures prove code paths; what an answer says is the real
//! model gate's.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test, with what it read"
)]

use std::sync::Arc;

use super::dto::{BotAskInput, BotHere};
use super::fake::{Fake, ScriptStep};
use crate::state::AppState;

/// `question` asked from `here` (none: Bot's own panel), the model
/// answering `answer`: the first request's prompt, as the model read it.
fn told(state: &Arc<AppState>, question: &str, here: Option<BotHere>, answer: &str) -> String {
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(answer, &[])], true),
        ScriptStep::answer(&[(answer, &[])], true),
        ScriptStep::answer(&[(answer, &[])], true),
    ]);
    super::commands::bot_ask_with(
        state,
        &BotAskInput {
            question: question.into(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here,
            setup: None,
        },
        &fake,
    )
    .unwrap();
    fake.requests.borrow()[0].prompt.clone()
}

/// The one line of `prompt` holding `needle`.
/// The line holding `needle`, a listing given one item a line (Bot v3)
/// read back as the one line the checks parse.
fn line_with(prompt: &str, needle: &str) -> String {
    let flat = super::agent::read_back::listing::flat(prompt);
    flat.lines()
        .find(|l| l.contains(needle))
        .map(str::to_owned)
        .unwrap_or_else(|| panic!("no line with {needle:?} in:\n{prompt}"))
}

/// 0.5.11 (no keyword routing): `question` asked with the model calling
/// `tool` with `args` first: every later request's prompt, joined (the
/// call's result as the model read it).
fn told_after(
    state: &Arc<AppState>,
    question: &str,
    tool: &str,
    args: serde_json::Value,
) -> String {
    let fake = Fake::steps(vec![
        ScriptStep::call(tool, args),
        ScriptStep::answer(&[("Done.", &[])], true),
        ScriptStep::answer(&[("Done.", &[])], true),
    ])
    .with_window(16384);
    super::commands::bot_ask_with(state, &BotAskInput::asking(question), &fake).unwrap();
    let prompts: Vec<String> = fake.requests.borrow()[1..]
        .iter()
        .map(|r| r.prompt.clone())
        .collect();
    prompts.join("\n")
}

/// 214: "what branch is web on" names the session and the project "web";
/// the world model's session line says its branch, first among its facts,
/// with its handle, and the turn isn't set aside (its context kept).
#[test]
fn a_named_sessions_branch_reaches_the_model() {
    let (_dir, state) = super::real_model_tests::count_state();
    let prompt = told(&state, "what branch is web on", None, "It is on main.");
    let line = line_with(&prompt, "on branch \u{201c}main\u{201d}");
    assert!(line.contains("session \u{201c}web"), "{line}");
    assert!(
        line.contains("], on branch"),
        "the branch leads, after the handle: {line}"
    );
    // The `world` tool's own read says the same, with the records to cite.
    let reads = super::tools::app_reads::AppReads::new(&state, crate::commands::now_millis());
    let cited =
        crate::features::ai::tools::reads::Reads::world_cited(&reads, "what branch is web on", &[])
            .unwrap();
    let (line, rows) = cited
        .iter()
        .find(|(l, _)| l.contains("on branch \u{201c}main\u{201d}"))
        .unwrap_or_else(|| panic!("{cited:?}"));
    assert!(line.starts_with("session \u{201c}web"), "{line}");
    assert_eq!(rows.first().map(|r| r.id.as_str()), Some("s-web"));
}

/// 215: a project's line names its sessions, each cited.
#[test]
fn a_projects_line_names_its_sessions() {
    let (_dir, state) = super::real_model_tests::count_state();
    // A turn first: it builds the world graph the `world` tool reads.
    let _ = told(&state, "which project is api in?", None, "api.");
    let reads = super::tools::app_reads::AppReads::new(&state, crate::commands::now_millis());
    let cited = crate::features::ai::tools::reads::Reads::world_cited(
        &reads,
        "which project is api in?",
        &[],
    )
    .unwrap();
    let (line, rows) = cited
        .iter()
        .find(|(l, _)| l.starts_with("project \u{201c}api\u{201d}"))
        .unwrap_or_else(|| panic!("{cited:?}"));
    assert!(line.contains("its 1 session: \u{201c}api"), "{line}");
    assert!(rows.iter().any(|r| r.id == "s-api"), "{rows:?}");
}

/// 221: "what's in the Release pool" gets the pool's tasks by state, each
/// with its handle.
#[test]
fn a_named_pools_tasks_reach_the_model() {
    let (_dir, state) = super::real_model_tests::count_state();
    let prompt = told(
        &state,
        "what's in the Release pool",
        None,
        "It holds three tasks.",
    );
    let line = line_with(&prompt, "pool \u{201c}Release\u{201d} [r");
    assert!(
        line.contains("3 tasks (") && line.contains("2 blocked") && line.contains("1 ready"),
        "{line}"
    );
    for task in [
        "Write the release notes",
        "Sign the build",
        "Tag the release",
    ] {
        assert!(
            line.contains(&format!("\u{201c}{task}\u{201d} [r")),
            "{task} cited: {line}"
        );
    }
}

/// 213, 220, 212. 0.5.11 (no keyword routing): no listing by the kind's
/// word; the model calls `records(find)` for the kind, and each task found
/// says its pool and each session its state and when.
#[test]
fn a_find_says_each_records_pool_and_state() {
    let (_dir, state) = super::real_model_tests::count_state();
    let first = told(&state, "list my tasks", None, "Three tasks.");
    assert!(!first.contains("Every one of your"), "{first}");
    let (_dir, state) = super::real_model_tests::count_state();
    let found = told_after(
        &state,
        "list my tasks",
        "records",
        serde_json::json!({"action": "find", "kind": "tasks", "state": "any"}),
    );
    for task in [
        "Write the release notes",
        "Sign the build",
        "Tag the release",
    ] {
        let line = found
            .lines()
            .find(|l| l.contains(&format!("task \u{201c}{task}\u{201d}")))
            .unwrap_or_else(|| panic!("{task}: {found}"));
        assert!(line.contains("pool \u{201c}Release\u{201d}"), "{line}");
    }
    let (_dir, state) = super::real_model_tests::count_state();
    let found = told_after(
        &state,
        "which session started first",
        "records",
        serde_json::json!({"action": "find", "kind": "sessions", "state": "any"}),
    );
    let web = found
        .lines()
        .find(|l| l.contains("session \u{201c}web"))
        .unwrap_or_else(|| panic!("{found}"));
    assert!(web.contains(", since "), "{web}");
}

/// 223: "what changed most recently" names no kind; what changed lately
/// comes in by what it asks (each kind's newest, with when), handled.
#[test]
fn what_changed_lately_comes_in_for_a_recent_change_question() {
    let (_dir, state) = super::real_model_tests::count_state();
    let prompt = told(
        &state,
        "what changed most recently",
        None,
        "api began waiting on you.",
    );
    // Bot v3: the head, then one record a line under it.
    let at = prompt
        .find("What changed lately, newest first")
        .unwrap_or_else(|| panic!("{prompt}"));
    let line = prompt[at..]
        .split("\n- ")
        .next()
        .unwrap_or_default()
        .split("\n\n")
        .next()
        .unwrap_or_default();
    let facts = line.split_once(":\n  - ").map_or("", |(_, f)| f);
    assert!(!facts.is_empty(), "one record a line: {line}");
    assert!(!facts.contains("; "), "{line}");
    assert!(line.contains("session \u{201c}api"), "{line}");
    assert!(line.contains("task \u{201c}"), "each kind's newest: {line}");
    assert!(line.contains("[r"), "handled: {line}");
    // A question about something else gets none.
    let prompt = told(&state, "how many accounts do I have", None, "Four.");
    assert!(!prompt.contains("What changed lately"), "{prompt}");
}

/// Must-pass 66 (the maintainer's complaint on 0.5.8: "There is no
/// information…"): on Rosa's and Maya's fixtures, from Bot and from Home,
/// "How often do you create Bot reports?" carries the reports' schedule
/// read now: three a day at 9:00 AM, 1:00 PM and 6:00 PM, each only when
/// something new happened, and where the times are changed.
#[test]
fn how_often_bot_reports_come_is_in_the_context() {
    for (persona, screen) in [("rosa", None), ("rosa", Some("Home")), ("maya", None)] {
        let fx = super::personas::fixture(persona).unwrap();
        let here = screen.map(|s| BotHere {
            screen: s.to_owned(),
            ..BotHere::default()
        });
        let prompt = told(
            &fx.state,
            "How often do you create Bot reports?",
            here,
            "Three times a day, at 9:00 AM, 1:00 PM and 6:00 PM, when something new happened.",
        );
        assert!(
            prompt.contains("3 times a day, at 9:00 AM, 1:00 PM and 6:00 PM"),
            "{persona} {screen:?}: {prompt}"
        );
        assert!(
            prompt.contains("One is written only when something new happened"),
            "{persona}: {prompt}"
        );
        assert!(
            prompt.contains("Scheduled work"),
            "where it is changed: {prompt}"
        );
        assert!(
            prompt.contains("the 1:00 PM one from 9:00 AM"),
            "the window each covers: {prompt}"
        );
    }
}

/// The feature nodes rank like any node: the usage readings' and the
/// watches' facts come for questions about them, read now, and not for a
/// question about something else.
#[test]
fn the_feature_nodes_come_in_by_what_is_asked() {
    let (_dir, state) = super::real_model_tests::count_state();
    let prompt = told(
        &state,
        "how fresh are my usage readings?",
        None,
        "Under 15 minutes old.",
    );
    assert!(
        prompt.contains("Usage readings, a feature of AI Juggler"),
        "{prompt}"
    );
    assert!(prompt.contains("under 15 minutes old"), "{prompt}");
    let prompt = told(
        &state,
        "do my watches tell me during quiet hours?",
        None,
        "Not unless set.",
    );
    assert!(
        prompt.contains("Watches, a feature of AI Juggler"),
        "{prompt}"
    );
    let prompt = told(&state, "what branch is web on", None, "main");
    assert!(!prompt.contains("a feature of AI Juggler"), "{prompt}");
}

/// The questions [`everything_aside`] reads as asides.
const READ_ASIDE: [&str; 3] = [
    "Remember: web matters most",
    "what branch is web on",
    "tell me a joke",
];

/// A fake embedding that reads [`READ_ASIDE`] beside the aside turns'
/// lines, work beside the work lines, every other text apart.
fn everything_aside(text: &str) -> crate::features::ai::engine::Embedding {
    super::fake_embeddings::aside_or_work(text, &READ_ASIDE, &[])
}

/// 228 and 229 (the told turns) and 214 (a named record): never set
/// aside, though their meaning reads as one, so their context stays; a
/// joke still is, and its card keeps only who the user is (the
/// complaints audit, 30 and 65).
#[test]
fn a_told_turn_or_a_named_record_is_never_aside() {
    let (_dir, state) = super::real_model_tests::count_state();
    let ask = |state: &Arc<AppState>, question: &str| {
        let fake = Fake::steps(vec![ScriptStep::answer(&[("Noted.", &[])], true)])
            .with_embedder(Box::new(everything_aside));
        let _ = super::commands::bot_ask_with(state, &BotAskInput::asking(question), &fake);
        fake.requests.borrow()[0].prompt.clone()
    };
    for question in &READ_ASIDE[..2] {
        let prompt = ask(&state, question);
        assert!(
            !prompt.contains("About Bot itself:"),
            "{question}: {prompt}"
        );
    }
    // 0.5.11: a follow-up ranks with the last exchange (its records'
    // words), so the joke is asked first, in a conversation of its own.
    let (_fresh_dir, fresh) = super::real_model_tests::count_state();
    let joke = ask(&fresh, READ_ASIDE[2]);
    assert!(joke.contains("About Bot itself:"), "{joke}");
    assert!(
        !joke.contains("- You use "),
        "no counts beside a joke: {joke}"
    );
}

/// The counting fixture with the capability matrix's records (run 8's
/// `matrix` set).
fn matrix_state() -> (tempfile::TempDir, Arc<AppState>) {
    let (dir, state) = super::real_model_tests::count_state();
    crate::features::subagents::count::tick(&state);
    super::capability_fixture::seed(&state, dir.path());
    (dir, state)
}

/// Run 8, cases 7, 14 and 55 ("Find the account called web.", "Find
/// the app called web." each claimed a match). 0.5.11 (no keyword
/// routing): the model's find of the kind by those words says no record
/// of the kind is called "web", naming whose name it is; a find that has
/// its record says nothing of it.
#[test]
fn a_find_by_a_name_no_record_of_the_kind_has_says_so() {
    let (_dir, state) = matrix_state();
    for (question, kind) in [
        ("Find the account called web.", "accounts"),
        ("Find the task called web.", "tasks"),
    ] {
        let found = told_after(
            &state,
            question,
            "records",
            serde_json::json!({"action": "find", "kind": kind, "words": "web"}),
        );
        assert!(
            found.contains("none is called 'web', a project's"),
            "{question}: {found}"
        );
    }
    let found = told_after(
        &state,
        "Find the pool called web.",
        "records",
        serde_json::json!({"action": "find", "kind": "pools", "words": "web"}),
    );
    assert!(!found.contains("is called \u{201c}web"), "{found}");
}

/// Run 8, case 130 ("What are the latest messages in the Team pool?"
/// got a made-up message): the pool's line says who wrote last and that
/// the words aren't there; a pool with none says so.
#[test]
fn a_named_pools_line_says_its_newest_message() {
    let (_dir, state) = matrix_state();
    let prompt = told(
        &state,
        "What are the latest messages in the Team pool?",
        None,
        "api wrote last.",
    );
    let line = line_with(&prompt, "pool \u{201c}Team\u{201d} [r");
    assert!(
        (line.contains("newest message from \u{201c}api\u{201d}")
            || line.contains("newest message from \u{201c}web\u{201d}"))
            && line.contains("(its words aren't here)"),
        "{line}"
    );
    assert!(!line.contains("Reviewing it now"), "{line}");
    let prompt = told(&state, "what's in the Release pool", None, "Three tasks.");
    let line = line_with(&prompt, "pool \u{201c}Release\u{201d} [r");
    assert!(line.contains("no messages"), "{line}");
}

/// Run 8, case 218 ("which project is api in?" said api is stuck): no
/// question offers a list of states to pick from.
#[test]
fn no_reasoning_question_lists_states() {
    let (_dir, state) = super::real_model_tests::count_state();
    let prompt = told(&state, "which project is api in?", None, "api.");
    assert!(!prompt.contains("stuck or done"), "{prompt}");
}

/// The control run's dog case: "my dog is called Biscuit" was in what the
/// user told, and the `world` lookup for "dog's name" didn't return it.
/// With the words' sentence embedding (the run's engine; here a fake one
/// where "dog" and "pet" texts are near), the note the user told comes
/// back by meaning for words it doesn't share, said as theirs.
#[test]
fn a_told_note_is_found_by_meaning() {
    use crate::features::ai::engine::Embedding;
    use crate::features::ai::tools::reads::Reads as _;
    let (_dir, state) = super::real_model_tests::count_state();
    // A turn first: it builds the world graph the `world` tool reads.
    let _ = told(&state, "which project is api in?", None, "api.");
    let world = super::world::gather(&state).unwrap();
    super::memory::remember(&state, &world, "my dog is called Biscuit", "t-dog")
        .unwrap()
        .unwrap();
    let near = |text: &str| Embedding {
        sentence: if ["dog", "pet"]
            .iter()
            .any(|w| text.to_lowercase().contains(w))
        {
            vec![1.0, 0.0]
        } else {
            vec![0.0, 1.0]
        },
        words: None,
    };
    let model = Fake::new().with_embedder(Box::new(near));
    assert!(super::graph_meaning::fill(&state, &model, 256) > 0);
    let reads = super::tools::app_reads::AppReads::new(&state, crate::commands::now_millis());
    // "pet's name" shares no word with the note: only its meaning finds it.
    let words = reads.world_meant("pet's name", &[], None).unwrap();
    assert!(
        !words.iter().any(|(l, _)| l.contains("Biscuit")),
        "{words:?}"
    );
    let meant = reads
        .world_meant("pet's name", &[], Some(&[1.0, 0.0]))
        .unwrap();
    let biscuit = meant
        .iter()
        .find(|(l, _)| l.contains("Biscuit"))
        .unwrap_or_else(|| panic!("{meant:?}"));
    assert!(!biscuit.0.to_lowercase().contains("noticed"), "{biscuit:?}");
}
