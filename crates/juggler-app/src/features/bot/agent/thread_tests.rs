//! 0.5.7 (the bank's real-engine run, classes A, B and G, and the
//! coordinator's control run): a follow-up's thread comes first in every
//! step, the screen's needs are context and never the answer, a sub-agent
//! is offered once the run has read, and answer-ready facts (the
//! Accounts' room, This Mac's load) come when the question is about them.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use super::budget::RunKind;
use super::{Goal, NoSink, Outcome, Place, RunCx, RunEnd, run};
use crate::features::ai::context::BOT_STEP;
use crate::features::ai::engine::Stop;
use crate::features::ai::tools::reads::Reads;
use crate::features::ai::tools::registry::register_all;
use crate::features::bot::dto::{BotLang, BotRowKind, BotState};
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::bot::talked::Thread;
use crate::features::bot::tools::tests::{Fixture, NOW, stop};
use crate::features::bot::world::tests_support::{account, row};

fn cx<'a>(
    reads: &'a dyn Reads,
    registry: &'a crate::features::ai::tools::registry::ToolRegistry,
    stop: &'a Stop,
) -> RunCx<'a> {
    RunCx {
        reads,
        registry,
        kind: RunKind::Turn,
        lane: None,
        on_device: true,
        last_messages: true,
        now_ms: NOW,
        stop,
        user_words: &[],
        drafts: true,
        budget: None,
        waited_ms: 0,
    }
}

fn ask(goal: &Goal, fake: &Fake) -> RunEnd {
    ask_on(goal, fake, true)
}

/// As [`ask`], on an engine on this computer or (`false`) elsewhere.
fn ask_on(goal: &Goal, fake: &Fake, on_device: bool) -> RunEnd {
    let fixture = Fixture::new();
    let registry = register_all().unwrap();
    let stop = stop();
    let cx = RunCx {
        on_device,
        ..cx(&fixture, &registry, &stop)
    };
    run(&cx, goal, fake, &mut NoSink)
}

fn goal(question: &str) -> Goal {
    Goal {
        question: question.to_owned(),
        lang: BotLang::En,
        ..Goal::default()
    }
}

fn on_home(question: &str) -> Goal {
    Goal {
        place: Place {
            screen: Some("Home".to_owned()),
            ..Place::default()
        },
        here: vec!["Screen: Home.".to_owned()],
        ..goal(question)
    }
}

/// The first step's prompt.
fn first_prompt(fake: &Fake) -> String {
    fake.requests.borrow()[0].prompt.clone()
}

/// The instructions (now with the conversation's and the small talk's
/// lines) fit their core share in every row, in each language, for a
/// question and a sub-agent, on either tool protocol: within its share,
/// an ordinary step borrows nothing from the droppable sections. (The
/// time is `<now>`'s, never the instructions'.)
#[test]
fn the_instructions_fit_their_share_in_every_row() {
    for row in &BOT_STEP {
        let share = row.share("instructions").unwrap().tokens;
        for text in super::prompt::every_instructions() {
            let tokens = crate::features::ai::run::estimate(&text);
            assert!(tokens <= share, "{tokens} > {share} at {}", row.window);
        }
    }
}

/// "and the other one?" (the bank's M-C1, M-C4, R-C5): the thread is the
/// first section, above the screen; the last exchanges carry what Bot
/// said; the records talked about and the others of their kind come with
/// their handles and state now, so the answer cites the other one with no
/// read. (An Account's use still comes from its usage reading, D-160.)
#[test]
fn a_follow_up_is_given_its_thread_above_the_screen() {
    let fake = Fake::new();
    let g = Goal {
        thread: Thread {
            recent: vec![(
                "how much room on work".to_owned(),
                "work is out: 100% of its window used.".to_owned(),
            )],
            talked: vec![account("work", 100)],
            others: vec![account("team", 42)],
            ..Thread::default()
        },
        ..on_home("and the other one?")
    };
    ask(&g, &fake);
    let prompt = first_prompt(&fake);
    let thread_at = prompt.find("This conversation so far").unwrap();
    let here_at = prompt.find("<screen>").unwrap();
    assert!(thread_at < here_at, "the thread ranks above the screen");
    assert!(prompt.contains(
        "The user asked: \u{201c}how much room on work\u{201d} \u{b7} I said: \u{201c}work is out: 100% of its window used.\u{201d}"
    ));
    assert!(
        prompt.contains("r1: account \u{201c}work\u{201d}"),
        "{prompt}"
    );
    assert!(
        prompt.contains("r2: account \u{201c}team\u{201d}"),
        "{prompt}"
    );

    let world = crate::features::bot::tools::tests::world();
    let fake = Fake::steps(vec![ScriptStep::answer(
        &[("\u{201c}api\u{201d} is working.", &["r2"])],
        true,
    )]);
    let g = Goal {
        thread: Thread {
            recent: vec![("is web done".to_owned(), "No, web asks you.".to_owned())],
            talked: vec![world.sessions[0].clone()],
            others: vec![world.sessions[1].clone()],
            ..Thread::default()
        },
        ..on_home("and the other one?")
    };
    let end = ask(&g, &fake);
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?} {:#?}", end.outcome, end.steps);
    };
    assert_eq!(
        checked.rows.first().map(|r| r.title.as_str()),
        Some("api"),
        "{checked:?} {:#?}",
        end.steps
    );
    assert_eq!(fake.calls.get(), 1, "answered from the thread, no read");
    assert_eq!(end.records_checked, 0, "context, not records read");
}

/// The bank's B and the coordinator's ruling: what needs the user ranks on
/// the whole question, like any context item. Asked on Home, a question
/// about what waits gets the needs whole, first, however it's phrased; any
/// other doesn't get them (the control run: their handles went into
/// unrelated reads), and no line in brief stands in for them.
#[test]
fn needs_rank_on_the_whole_question() {
    let whole = "What needs you now (read by code, complete)";
    for asked in [
        "anything for me to look at?",
        "whats wating on me",
        "anything I should do",
        "what's waiting",
    ] {
        let fake = Fake::new();
        ask(&on_home(asked), &fake);
        let prompt = first_prompt(&fake);
        let world_at = prompt
            .find("<context>")
            .unwrap_or_else(|| panic!("{asked}: {prompt}"));
        let needs_at = prompt
            .find(whole)
            .unwrap_or_else(|| panic!("{asked}: {prompt}"));
        assert!(needs_at > world_at, "{asked}: {prompt}");
        assert!(
            prompt[world_at..needs_at].lines().count() <= 2,
            "{asked}: the needs come first: {prompt}"
        );
        assert!(!prompt.contains("In brief"), "{asked}: {prompt}");
    }
    // The control run, must 11. 0.5.11 (no keyword routing): what
    // finished, asked in its own words, cuts nothing and gets no sentence
    // of code's; the needs line, when it ranks, carries its "finished in
    // the last day: N" item as data.
    let fake = Fake::new();
    ask(&on_home("what finished today"), &fake);
    let prompt = first_prompt(&fake);
    assert!(
        !prompt.contains("Nothing finished in the last day"),
        "{prompt}"
    );
    if prompt.contains(whole) {
        assert!(
            prompt.contains("\n  - finished in the last day: "),
            "{prompt}"
        );
    }
    for asked in ["thx", "is the feed thing done?"] {
        let fake = Fake::new();
        ask(&on_home(asked), &fake);
        let prompt = first_prompt(&fake);
        assert!(!prompt.contains(whole), "{asked}: {prompt}");
        assert!(!prompt.contains("In brief"), "{asked}: {prompt}");
    }
}

/// A read that returns what the context already holds says so without
/// repeating the needs (it made the needs the answer of other questions).
#[test]
fn a_repeated_read_never_repeats_the_needs() {
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "find", "state": "needs_you"}),
        ),
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "find", "kind": "sessions", "state": "needs_you"}),
        ),
        ScriptStep::answer(&[("\u{201c}web\u{201d} asks you.", &["r1"])], true),
    ]);
    ask(&on_home("what needs me"), &fake);
    for request in fake.requests.borrow().iter().skip(1) {
        let from = request.prompt.find("Result of").unwrap_or(0);
        assert!(
            !request.prompt[from..].contains("What needs you now ("),
            "{}",
            request.prompt
        );
    }
}

/// G (the bank's 39.4 s "what needs me"; the must-pass run's
/// "Summarize what …" sub-agents): a sub-agent is offered once the run has
/// read something, never on the first step; on an engine on this computer
/// only when what it read doesn't fit one call.
#[test]
fn a_sub_agent_is_offered_once_the_run_has_read() {
    let script = Fake::finds_api;
    let offers = |fake: &Fake, n: usize| {
        let requests = fake.requests.borrow();
        requests[n]
            .tools
            .as_ref()
            .map(|t| serde_json::to_string(t).unwrap())
            .unwrap_or_default()
            + &requests[n].instructions
    };
    let elsewhere = script();
    ask_on(&goal("is api working"), &elsewhere, false);
    assert!(!offers(&elsewhere, 0).contains("delegate"));
    assert!(offers(&elsewhere, 1).contains("delegate"));
    let here = script();
    ask(&goal("is api working"), &here);
    assert!(!offers(&here, 0).contains("delegate"));
    assert!(
        !offers(&here, 1).contains("delegate"),
        "one small read fits one call"
    );
}

/// A tool's task text never reaches the user's words (the must-pass run:
/// "I'm not sure what you mean by “summarize what the checkout-tests
/// session…”"): a sub-agent's words that quote its task are dropped, and
/// only its records come back.
#[test]
fn a_sub_agents_task_never_reaches_the_answer() {
    let task = "Summarize what the api session is doing now.";
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "find", "words": "zebra"}),
        ),
        ScriptStep::call("delegate", serde_json::json!({"task": task, "refs": []})),
        ScriptStep::Text(
            "I'm not sure what you mean by \u{201c}summarize what the api session is doing now\u{201d}.".to_owned(),
        ),
        // 0.5.7 (P1): sent back to read first, it asks back again; a
        // sub-agent's question back never reaches its caller.
        ScriptStep::Text(
            "I'm not sure what you mean by \u{201c}summarize what the api session is doing now\u{201d}.".to_owned(),
        ),
        ScriptStep::answer(&[("\u{201c}api\u{201d} is working.", &["r1"])], true),
    ]);
    let end = ask_on(&goal("what is api doing"), &fake, false);
    let sub = end
        .steps
        .iter()
        .find(|s| s.kind == Some(super::StepKind::Sub))
        .unwrap();
    assert_ne!(sub.outcome, "answered", "{:#?}", end.steps);
    let parent_next = &fake.requests.borrow()[4];
    assert!(
        !parent_next.prompt.contains("not sure what you mean"),
        "{}",
        parent_next.prompt
    );
}

/// The screen's own record is said with its state now (on a session's
/// page "is it stuck?" is about it).
#[test]
fn the_screens_record_is_said_with_its_state() {
    let here = crate::features::bot::dto::BotHere {
        screen: "Session".to_owned(),
        about: Some(crate::features::bot::dto::BotRef {
            kind: crate::features::ai::tools::RefKind::Session,
            id: "tf-cleanup".to_owned(),
            name: "tf-cleanup".to_owned(),
            at: 0,
        }),
        ..crate::features::bot::dto::BotHere::default()
    };
    let stuck = row(BotRowKind::Session, "tf-cleanup", Some(BotState::Stuck));
    let mut chips = Vec::new();
    let lines = super::given::here_lines_live(&here, &mut chips, true, Some((&stuck, NOW, 0)));
    assert!(
        lines[1].starts_with("It is the page of @1: session \u{201c}tf-cleanup\u{201d}, "),
        "{lines:?}"
    );
    assert!(lines[1].contains("stuck"), "{lines:?}");
    let off = super::given::here_lines_live(&here, &mut chips, false, Some((&stuck, NOW, 0)));
    assert_eq!(
        off[1], "It is the page of @1 session.",
        "names stay on this Mac"
    );
}

/// The must-pass run's empty answers ("work just died", "is it working or
/// what?"): a refused draft is quoted back in the goal, a core section; a
/// long one passed its share and the question failed `TooLong` with no
/// words. The note now fits what the goal has left, the part to change
/// whole, and the second draft answers.
#[test]
fn a_long_refused_draft_never_fails_the_question() {
    // Bot v3 §3.6: code says a sentence said twice once, so the long draft
    // is long in sentences of its own; each names a figure nothing given
    // holds, so the tiers send it back (it was the old check's refusal).
    let long = format!(
        "{} I can't confirm it.",
        (1..=14)
            .map(|k| format!(
                "The pool number {k} holds {} tasks for the web session. ",
                k * 37
            ))
            .collect::<String>()
    );
    let fake = Fake::steps(vec![
        ScriptStep::Text(long),
        ScriptStep::Text("3+5 is 8.".to_owned()),
    ]);
    let end = ask(&goal("what is 3+5"), &fake);
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?} {:#?}", end.outcome, end.steps);
    };
    assert_eq!(checked.parts[0].text, "3+5 is 8.");
    let second = &fake.requests.borrow()[1].prompt;
    assert!(second.contains("Note from AI Juggler"), "{second}");

    let note = format!(
        "Sent back. Your draft: \u{201c}{}\u{201d} The part to change: \u{201c}I can't confirm it.\u{201d}. Write the same answer without that problem.",
        "word ".repeat(200)
    );
    let fitted = super::given::fit_note(&note, 60);
    assert!(
        crate::features::ai::run::estimate(&fitted) <= 60,
        "{fitted}"
    );
    assert!(fitted.contains("The part to change"), "{fitted}");
    assert_eq!(super::given::fit_note("short", 60), "short");
}

/// Turn budget (the must-pass run's slowest turns came from send-backs):
/// a draft sent back gets its redraft as the very next step; with the
/// budget of two redrafts used, the turn settles. 0.5.9 (the coordinator's ruling, rows 65 and
/// 66): the redraft keeps every tool, since what the send-back asks may
/// need a read or `remember`.
#[test]
fn a_draft_sent_back_gets_one_redraft_next_with_its_tools() {
    let fake = Fake::steps(vec![
        ScriptStep::Text("Paris is the capital. You have 4321 pools.".to_owned()),
        ScriptStep::Text("Paris is the capital. You have 977 pools.".to_owned()),
        ScriptStep::Text("Paris is the capital.".to_owned()),
    ]);
    let end = ask(&goal("what is the capital of France"), &fake);
    let requests = fake.requests.borrow();
    // Bot v3 §3.6, the coordinator's one-budget ruling: two redrafts in
    // all, then the turn settles (it was one redraft).
    assert_eq!(requests.len(), 3, "two redrafts, then the turn settles");
    let offered = serde_json::to_string(&requests[1].tools).unwrap();
    assert!(offered.contains("answer"), "{offered}");
    assert!(offered.contains("\"name\":\"records\""), "{offered}");
    assert!(offered.contains("\"name\":\"remember\""), "{offered}");
    assert!(
        !matches!(end.outcome, Outcome::Failed(_)),
        "{:?}",
        end.outcome
    );
}

/// The coordinator's control run, item 3: answer-ready facts. "Which
/// account has room" finds each Account's room in its context, with
/// handles, so step 1 needs no read; a question about something else
/// doesn't carry it.
#[test]
fn the_accounts_room_is_given_when_the_question_is_about_it() {
    let fake = Fake::new();
    let end = ask(&goal("which account has room"), &fake);
    let prompt = first_prompt(&fake);
    assert!(
        prompt.contains("Accounts' room now (read by code, complete):"),
        "{prompt}"
    );
    assert!(prompt.contains("% of its"), "{prompt}");
    assert!(
        end.steps
            .iter()
            .any(|s| s.line.key == "seeded_room" && !s.refs.is_empty()),
        "{:#?}",
        end.steps
    );
    let fake = Fake::new();
    ask(&goal("what's a webhook"), &fake);
    assert!(!first_prompt(&fake).contains("Accounts' room"));
}

/// Item 3: a question about how the computer is doing finds This Mac's
/// load in its context.
#[test]
fn this_macs_load_is_given_when_the_question_is_about_it() {
    let fake = Fake::new();
    ask(&goal("the computer is slow and the fans are loud"), &fake);
    let prompt = first_prompt(&fake);
    assert!(
        // D-52's seam: "Mac" on macOS, "computer" elsewhere.
        prompt.contains(&format!(
            "This {}'s load now (read by code, why: ",
            juggler_platform::system::computer_noun().0
        )),
        "{prompt}"
    );
    assert!(prompt.contains("\n  - memory pressure normal"), "{prompt}");
    let fake = Fake::new();
    ask(&goal("how many pools"), &fake);
    assert!(!first_prompt(&fake).contains("This Mac's load"));
}

/// Item 3: each state in the needs says its exact count; past the first
/// few the rest are counted ("what failed?" got "And 3 more." and read
/// again).
#[test]
fn the_needs_line_counts_each_state_exactly() {
    use crate::features::bot::tools::count::needs_line_of;
    let failed: Vec<_> = ["a", "b", "c", "d"]
        .iter()
        .map(|t| row(BotRowKind::Session, t, Some(BotState::Failed)))
        .collect();
    let handles: Vec<String> = (1..=4).map(|n| format!("r{n}")).collect();
    assert_eq!(
        needs_line_of(&failed, &handles, NOW),
        "What needs you now (read by code, complete): 4 sessions failed: \u{201c}a\u{201d} [r1], \u{201c}b\u{201d} [r2], \u{201c}c\u{201d} [r3] and 1 more."
    );
    assert_eq!(
        needs_line_of(&failed[..2], &handles, NOW),
        "What needs you now (read by code, complete): 2 sessions failed: \u{201c}a\u{201d} [r1] and \u{201c}b\u{201d} [r2]."
    );
}

/// 0.5.11 (the 0.5.70 gate's dropped facts, "how long has it waited"):
/// a session waiting on the user says since when and how long, after
/// what it asks; one with no time says none.
#[test]
fn the_needs_line_says_how_long_a_session_has_waited() {
    use crate::features::bot::tools::count::needs_line_of;
    let mut asks = row(BotRowKind::Session, "deploy-docs", Some(BotState::AsksYou));
    asks.quote = Some("Ship the docs now?".to_owned());
    asks.at_ms = Some(NOW - 40 * 60_000);
    let line = needs_line_of(&[asks.clone()], &["r1".to_owned()], NOW);
    assert!(
        line.contains("asks: \u{201c}Ship the docs now?\u{201d} It has waited since "),
        "{line}"
    );
    assert!(line.ends_with("(40 minutes ago)."), "{line}");
    asks.at_ms = None;
    let line = needs_line_of(&[asks], &["r1".to_owned()], NOW);
    assert!(!line.contains("waited"), "{line}");
}

/// 0.5.7 (P2, must 5, 9, 10 and 45): an out-of-usage session says until
/// when; what finished in the last day follows the needs, newest first,
/// the first few named and the rest counted; older ones and open ones
/// aren't in it.
#[test]
fn the_needs_line_says_until_when_and_what_finished_lately() {
    use crate::features::bot::tools::count::{finished_lately, finished_line_of, needs_line_of};
    use crate::features::bot::world::World;
    let hour = 3_600_000;
    let mut out = row(
        BotRowKind::Session,
        "billing-migration",
        Some(BotState::Limit),
    );
    out.resets_at_ms = Some(NOW + 2 * hour);
    let line = needs_line_of(&[out.clone()], &["r1".to_owned()], NOW);
    assert!(
        line.contains("\u{201c}billing-migration\u{201d} [r1] is out of usage until "),
        "{line}"
    );
    // A reset already past says no time.
    out.resets_at_ms = Some(NOW - hour);
    assert!(needs_line_of(&[out], &[], NOW).contains("reached its limit"));
    let mut sessions = Vec::new();
    for (title, state, ago) in [
        ("b", BotState::Finished, 2 * hour),
        ("a", BotState::Finished, hour),
        ("c", BotState::Finished, 3 * hour),
        ("d", BotState::Finished, 4 * hour),
        ("two days", BotState::Finished, 48 * hour),
        ("running", BotState::Working, hour),
    ] {
        let mut r = row(BotRowKind::Session, title, Some(state));
        r.at_ms = Some(NOW - ago);
        sessions.push(r);
    }
    let world = World {
        now_ms: NOW,
        offset_hours: 0,
        sessions,
        tasks: Vec::new(),
        tasks_beyond: 0,
        accounts: Vec::new(),
        removed: Vec::new(),
        projects: Vec::new(),
        pools: Vec::new(),
        listed: None,
    };
    let finished = finished_lately(&world);
    let titles: Vec<&str> = finished.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(titles, ["a", "b", "c", "d"]);
    let handles: Vec<String> = (1..=3).map(|n| format!("r{n}")).collect();
    let said = finished_line_of(&finished, &handles, NOW).unwrap();
    assert!(
        said.starts_with(
            "Finished in the last day (4, newest first; 4 of them today): the session \u{201c}a\u{201d} [r1] ("
        ),
        "{said}"
    );
    assert!(said.ends_with(" and 1 more."), "{said}");
    assert_eq!(finished_line_of(&[], &[], NOW), None);
    // The control run, must 11: one today beside yesterday's, said apart.
    let mut yesterday = finished[1].clone();
    yesterday.at_ms = Some(NOW - 26 * hour);
    let two = [finished[0].clone(), yesterday];
    let said = finished_line_of(&two, &handles, NOW).unwrap();
    assert!(
        said.starts_with(
            "Finished in the last day (2, newest first). Today only one: the session \u{201c}a\u{201d} [r1] ("
        ),
        "{said}"
    );
    assert!(
        said.contains(". Before today: the session \u{201c}b\u{201d} [r2] ("),
        "{said}"
    );
}

/// Item 2 with the north star's whole-prompt search: a question whose
/// words miss the needs' description but whose meaning is near it brings
/// them in, and says why; without embeddings the words rank alone.
#[test]
fn the_meaning_brings_in_what_the_words_miss() {
    let near = "anything you should look at";
    let embedder = move |text: &str| {
        // "on fire" means what the clause says; everything else is apart.
        let mut v = vec![0.0_f32; 64];
        let at = if text.contains("fire") || text == near {
            0
        } else {
            1 + text.bytes().map(usize::from).sum::<usize>() % 63
        };
        v[at] = 1.0;
        crate::features::ai::engine::Embedding {
            sentence: v,
            words: None,
        }
    };
    let asked = "is something on fire";
    let fake = Fake::new();
    ask(&goal(asked), &fake);
    assert!(!first_prompt(&fake).contains("What needs you now"));
    let fake = Fake::new().with_embedder(Box::new(embedder));
    let end = ask(&goal(asked), &fake);
    assert!(
        first_prompt(&fake).contains("What needs you now (read by code, complete)"),
        "{}",
        first_prompt(&fake)
    );
    let seeded = end
        .steps
        .iter()
        .find(|s| s.line.key == "seeded_needs")
        .unwrap();
    assert_eq!(
        seeded.line.args,
        [format!("the question reads like \u{201c}{near}\u{201d}")]
    );
}

/// Item 1: the last three exchanges go with a follow-up, each with what I
/// said.
#[test]
fn the_last_three_exchanges_go_with_a_follow_up() {
    let recent: Vec<(String, String)> = (1..=3)
        .map(|n| (format!("question {n}"), format!("answer {n}")))
        .collect();
    let g = Goal {
        thread: Thread {
            recent,
            ..Thread::default()
        },
        ..goal("and then?")
    };
    let fake = Fake::new();
    ask(&g, &fake);
    let prompt = first_prompt(&fake);
    for n in 1..=3 {
        assert!(
            prompt.contains(&format!(
                "The user asked: \u{201c}question {n}\u{201d} \u{b7} I said: \u{201c}answer {n}\u{201d}"
            )),
            "{prompt}"
        );
    }
}

/// The 0.5.10 instructions (the maintainer's ruling after the gate),
/// each example its condition in words (the gate on slices 2-4: a quoted
/// reply was copied into unrelated answers): an order is said where the
/// user does it, never "can't yet"; the memory question reads `<user>`
/// and `<context>`; the answer's shape is said.
#[test]
fn the_instructions_are_0_5_10s_with_no_reply_to_copy() {
    let text = super::prompt::instructions(BotLang::En, false, true);
    for example in [
        "asked to act (\u{201c}stop api\u{201d}) \u{2192} you don't, then where in AI Juggler they do it, from <context>.",
        "reply from <user> and <context> lines about Bot",
        "records(action usage, ref its handle)",
        "You only read, remember and draft: never say you did or will act.",
        super::prompt::SHAPE_RULE,
    ] {
        assert!(text.contains(example), "{example}: {text}");
    }
    for gone in ["8.\u{201d}", "Anytime", "I can't", "can't yet", "own words"] {
        assert!(!text.contains(gone), "{gone}: {text}");
    }
}
