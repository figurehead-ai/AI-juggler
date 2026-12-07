//! 0.5.7 (the bank's real-engine run, classes A, B and G): a follow-up's
//! thread comes first in every step, the screen's needs are context and
//! never the answer, and a sub-agent is offered once the run has read.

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
/// question and a sub-agent, on either tool protocol, with the longest
/// line of now: a core section past its share fails the whole question.
#[test]
fn the_instructions_fit_their_share_in_every_row() {
    let now = "Now: Wednesday, 30 September 2026, 12:59 PM; Time zone: America/Argentina/ComodRivadavia, UTC-03:00";
    for row in &BOT_STEP {
        let share = row.share("instructions").unwrap().tokens;
        for lang in [BotLang::En, BotLang::De] {
            for sub in [false, true] {
                for native in [false, true] {
                    let text = super::prompt::instructions(lang, now, sub, native);
                    let tokens = crate::features::ai::run::estimate(&text);
                    assert!(tokens <= share, "{tokens} > {share} at {}", row.window);
                }
            }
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
        },
        ..on_home("and the other one?")
    };
    ask(&g, &fake);
    let prompt = first_prompt(&fake);
    let thread_at = prompt.find("This conversation so far").unwrap();
    let here_at = prompt.find("Where the user is asking from").unwrap();
    assert!(thread_at < here_at, "the thread ranks above the screen");
    assert!(prompt.contains(
        "You asked: \u{201c}how much room on work\u{201d} \u{b7} I said: \u{201c}work is out: 100% of its window used.\u{201d}"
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
/// other gets them in one line after its own hits, never leading.
#[test]
fn needs_rank_on_the_whole_question() {
    let whole = "What needs you now (read by code, complete)";
    let brief = "In brief, 2 wait on you now.";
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
            .find("What AI Juggler connects to this question")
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
    for asked in ["what finished today", "thx", "is the feed thing done?"] {
        let fake = Fake::new();
        ask(&on_home(asked), &fake);
        let prompt = first_prompt(&fake);
        assert!(!prompt.contains(whole), "{asked}: {prompt}");
        assert!(prompt.contains(brief), "{asked}: {prompt}");
    }
    // By name, in brief, only the one the question names.
    let fake = Fake::new();
    ask(&on_home("and the work thing?"), &fake);
    assert!(
        first_prompt(&fake).contains(
            "In brief, 2 wait on you now, among them \u{201c}work\u{201d}, which runs low."
        ),
        "{}",
        first_prompt(&fake)
    );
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
    let script = || {
        Fake::steps(vec![
            ScriptStep::call(
                "records",
                serde_json::json!({"action": "find", "words": "api"}),
            ),
            ScriptStep::answer(&[("\u{201c}api\u{201d} is working.", &["r1"])], true),
        ])
    };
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
        ScriptStep::answer(&[("\u{201c}api\u{201d} is working.", &["r1"])], true),
    ]);
    let end = ask_on(&goal("what is api doing"), &fake, false);
    let sub = end
        .steps
        .iter()
        .find(|s| s.kind == Some(super::StepKind::Sub))
        .unwrap();
    assert_ne!(sub.outcome, "answered", "{:#?}", end.steps);
    let parent_next = &fake.requests.borrow()[3];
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
    let long = format!(
        "{} I can't confirm it.",
        "The web session is waiting on you and the work account runs low. ".repeat(14)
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
/// a draft sent back for its wording gets one redraft as the very next
/// step, with nothing else offered; a second refusal settles the turn.
#[test]
fn a_draft_sent_back_for_its_wording_gets_one_redraft_next() {
    let fake = Fake::steps(vec![
        ScriptStep::Text("I can't confirm it.".to_owned()),
        ScriptStep::Text("I can't confirm it either.".to_owned()),
        ScriptStep::Text("3+5 is 8.".to_owned()),
    ]);
    let end = ask(&goal("what is 3+5"), &fake);
    let requests = fake.requests.borrow();
    assert_eq!(requests.len(), 2, "one redraft, then the turn settles");
    let offered = serde_json::to_string(&requests[1].tools).unwrap();
    assert!(offered.contains("answer"), "{offered}");
    assert!(!offered.contains("\"name\":\"records\""), "{offered}");
    assert!(
        !matches!(end.outcome, Outcome::Failed(_)),
        "{:?}",
        end.outcome
    );
}
