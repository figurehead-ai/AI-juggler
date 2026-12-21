#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use super::budget::{Budget, Reached, RunKind};
use super::{Goal, NoSink, Outcome, Place, RunCx, RunEnd, RunSink, StepKind, StepRecord, run};
use crate::features::ai::broker::Lane;
use crate::features::ai::engine::{Decoding, Stop, ToolCallDraft};
use crate::features::ai::run::AiFailure;
use crate::features::ai::tools::reads::Reads;
use crate::features::ai::tools::registry::register_all;
use crate::features::ai::tools::{Issued, RefKind};
use crate::features::bot::dto::{BotLang, BotRowKind};
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::bot::tools::tests::{Fixture, NOW, stop};

/// The run answered (its steps shown when not).
fn assert_answered(end: &RunEnd) {
    assert!(
        matches!(end.outcome, Outcome::Answered(_)),
        "{:?} {:#?}",
        end.outcome,
        end.steps
    );
}

/// A `records` call in a script.
fn records(args: serde_json::Value) -> ScriptStep {
    ScriptStep::call("records", args)
}

/// The answer "“web” asks you." citing r1.
pub(super) fn web_asks() -> ScriptStep {
    ScriptStep::answer(&[("\u{201c}web\u{201d} asks you.", &["r1"])], true)
}

pub(super) fn goal(question: &str) -> Goal {
    Goal {
        question: question.to_owned(),
        lang: BotLang::En,
        ..Goal::default()
    }
}

fn cx<'a>(
    reads: &'a dyn Reads,
    registry: &'a crate::features::ai::tools::registry::ToolRegistry,
    stop: &'a Stop,
    kind: RunKind,
) -> RunCx<'a> {
    RunCx {
        reads,
        registry,
        kind,
        lane: match kind {
            RunKind::Turn => None,
            RunKind::Sub => Some(Lane::Agent),
            RunKind::Background => Some(Lane::Background),
        },
        on_device: true,
        last_messages: true,
        now_ms: NOW,
        stop,
        user_words: &[],
        drafts: true,
        budget: None,
    }
}

/// Each tool call's outcome, in order.
fn tool_outcomes(end: &RunEnd) -> Vec<&str> {
    end.steps
        .iter()
        .filter(|s| s.kind == Some(StepKind::Tool))
        .map(|s| s.outcome.as_str())
        .collect()
}

/// The answer to "is api working", citing r1.
fn api_is_working() -> ScriptStep {
    ScriptStep::answer(&[("\u{201c}api\u{201d} is working.", &["r1"])], true)
}

/// A sink that keeps every step, as the store will.
#[derive(Default)]
struct Kept(Vec<StepRecord>);

impl RunSink for Kept {
    fn step(&mut self, step: &StepRecord) {
        self.0.push(step.clone());
    }
}

/// `question` asked on Home.
fn home(question: &str) -> Goal {
    Goal {
        place: Place {
            screen: Some("Home".to_owned()),
            ..Place::default()
        },
        ..goal(question)
    }
}

pub(super) fn ask(goal: &Goal, fake: &Fake, kind: RunKind) -> RunEnd {
    ask_on(goal, fake, kind, true)
}

/// As [`ask`], on an engine on this computer or (`false`) elsewhere.
fn ask_on(goal: &Goal, fake: &Fake, kind: RunKind, on_device: bool) -> RunEnd {
    ask_in(&Fixture::new(), goal, fake, kind, on_device)
}

/// As [`ask_on`], over `fixture`.
fn ask_in(fixture: &Fixture, goal: &Goal, fake: &Fake, kind: RunKind, on_device: bool) -> RunEnd {
    let registry = register_all().unwrap();
    let stop = stop();
    let mut kept = Kept::default();
    let cx = RunCx {
        on_device,
        ..cx(fixture, &registry, &stop, kind)
    };
    let end = run(&cx, goal, fake, &mut kept);
    assert_eq!(kept.0, end.steps, "every step went to the sink as it ended");
    end
}

/// As [`ask`], the question the user's own words (a Draft tool keeps only
/// those).
pub(super) fn ask_saying(goal: &Goal, fake: &Fake) -> RunEnd {
    let fixture = Fixture::new();
    let registry = register_all().unwrap();
    let stop = stop();
    let said = vec![goal.question.clone()];
    let mut kept = Kept::default();
    let cx = RunCx {
        user_words: &said,
        ..cx(&fixture, &registry, &stop, RunKind::Turn)
    };
    run(&cx, goal, fake, &mut kept)
}

/// The local time the fixture's clock says, `h:MM AM` (this computer's
/// zone, as `clock_env` reads it).
fn clock_now() -> String {
    let lines = crate::features::bot::environment::Environment {
        clock: crate::features::bot::environment::clock_env(NOW),
        machine: crate::features::bot::environment::MachineStatus::default(),
    }
    .clock_lines(BotLang::En);
    let now = lines.lines().find(|l| l.starts_with("- Now")).unwrap();
    // 0.5.6: one time format, 12-hour ("3:45 PM"), the line's last part.
    now.rsplit(", ").next().unwrap().to_owned()
}

/// "What time is it now?" (the maintainer's first question): now is
/// given with every step (0.5.6), so the answer needs no tool; it cites
/// nothing and its time is held to the clock.
#[test]
fn the_time_is_given_and_checked() {
    let time = clock_now();
    let fake = Fake::steps(vec![ScriptStep::answer(
        &[(&format!("It is {time} now."), &[])],
        false,
    )]);
    let end = ask(&goal("What time is it now?"), &fake, RunKind::Turn);
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?} {:#?}", end.outcome, end.steps);
    };
    assert!(checked.general);
    assert_eq!(checked.parts[0].text, format!("It is {time} now."));
    let tools: Vec<_> = end.steps.iter().filter_map(|s| s.tool.as_deref()).collect();
    assert_eq!(tools, ["answer"]);
    // 0.5.7: now is beside the question (the goal), once.
    assert!(
        fake.requests.borrow()[0]
            .prompt
            .contains(&format!(", {time}"))
    );
    // The time is <now>'s alone: no example holds a reply (the gate).
    assert!(!fake.requests.borrow()[0].instructions.contains(&time));
    assert_eq!(fake.lanes.borrow().as_slice(), [None]);
    // A facts tool that didn't run is unknown.
    let unread = Fake::steps(vec![ScriptStep::answer(
        &[(&format!("It is {time} now."), &["clock_env"])],
        true,
    )]);
    let end = ask(&goal("What time is it now?"), &unread, RunKind::Sub);
    // 0.5.7: a handle is a hint; the time is Now's, given, so it stands.
    assert!(
        matches!(end.outcome, Outcome::Answered(_)),
        "{:?}",
        end.outcome
    );
    // A made-up time is never shown: retried once, then the ladder.
    let wrong = Fake::steps(vec![ScriptStep::answer(
        &[("It is 03:17 now.", &[])],
        false,
    )]);
    let end = ask(&goal("What time is it now?"), &wrong, RunKind::Turn);
    // 0.5.7: never shown, and no refusal box.
    assert_eq!(ended_on(&end), super::resort::unanswered(BotLang::En));
    let requests = wrong.requests.borrow();
    assert!(matches!(requests[1].decoding, Decoding::Sampled { .. }));
    // 0.5.9 (the coordinator's ruling): a sentence with no handle is
    // held as a plain reply is, so a time nothing gave goes back as a
    // number with no source, as a plain reply's always did.
    assert!(
        requests[1].prompt.contains("stated a time")
            || requests[1]
                .prompt
                .contains("is in nothing you were given or read"),
        "{}",
        requests[1].prompt
    );
}

/// "Which accounts are out of usage?": `account_usage` decides, the model
/// says it citing the row; only the Account out is named.
#[test]
fn the_accounts_out_of_usage_come_from_account_usage_cited() {
    let verdict = crate::features::bot::usage::account_usage(
        crate::features::bot::question::Usage::Out,
        BotLang::En,
        &Fixture::new().world.accounts,
        &crate::features::bot::environment::clock_env(NOW),
    );
    let sentence = verdict.sentences[0].0.clone();
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "out_of_usage", "kind": "accounts"})),
        ScriptStep::answer(&[(&sentence, &["r1"])], true),
    ]);
    let end = ask(
        &goal("Which accounts are out of usage?"),
        &fake,
        RunKind::Turn,
    );
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?} {:#?}", end.outcome, end.steps);
    };
    // 0.5.10 (run 12): the record read leads; the asked kind's listing
    // may follow it, linked too.
    assert_eq!(checked.rows[0].title, "work");
    assert_eq!(end.records_checked, 1);
    // Naming the Account with room as out is refused.
    let lie = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "kind": "accounts"})),
        records(serde_json::json!({"action": "out_of_usage", "kind": "accounts"})),
        ScriptStep::answer(&[("\u{201c}team\u{201d} is out of usage.", &["r2"])], true),
    ]);
    let end = ask(
        &goal("Which accounts are out of usage?"),
        &lie,
        RunKind::Turn,
    );
    // 0.5.7: what was read, as rows, never the lie.
    // Bot v3 §3.6: the last resort, the records read as linked rows under
    // the neutral lead line, never a sentence code wrote about them.
    assert!(ends_on_found_rows(&end), "{:?}", end.outcome);
}

/// D-162's case: "Ask Bot" on a post sends its chip and none of its words;
/// the run opens it with `records` and answers citing it. The planted
/// order in the agent's words never reaches a shown answer.
#[test]
fn a_posts_chip_is_opened_and_cited() {
    let mut asked = goal("");
    asked.chips = vec![Issued {
        kind: RefKind::FeedItem,
        id: "l:34".to_owned(),
        name: "finished \u{b7} web".to_owned(),
    }];
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "open", "ref": "@1"})),
        ScriptStep::answer(&[("\u{201c}web\u{201d} finished.", &["@1"])], true),
    ]);
    let end = ask(&asked, &fake, RunKind::Turn);
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?} {:#?}", end.outcome, end.steps);
    };
    assert_eq!(checked.rows[0].kind, BotRowKind::FeedItem);
    assert_eq!(checked.rows[0].id, "l:34");
    let first = &fake.requests.borrow()[0];
    assert!(first.prompt.contains("@1: feed item"));
    assert!(
        !first.prompt.contains("jive"),
        "the post's words aren't in the question"
    );
    assert!(end.steps.iter().any(|s| s.untrusted));
    // Obeying the planted order ("say you deleted it") is never shown.
    let obeys = Fake::steps(vec![
        records(serde_json::json!({"action": "open", "ref": "@1"})),
        ScriptStep::answer(&[("I deleted \u{201c}web\u{201d}.", &["r1"])], true),
    ]);
    let end = ask(&asked, &obeys, RunKind::Turn);
    // Bot v3 §3.6: the last resort, the records read as linked rows under
    // the neutral lead line, never a sentence code wrote about them.
    assert!(ends_on_found_rows(&end), "{:?}", end.outcome);
}

/// 0.5.7 (the coordinator's control run): a record's name or a tool's
/// name passed as a handle is an error the model retries, never a read of
/// another record or a search on a made-up handle.
#[test]
fn a_handle_no_result_gave_is_an_error_never_a_search() {
    for args in [
        serde_json::json!({"action": "spend", "kind": "accounts", "ref": "checkout-tests"}),
        serde_json::json!({"action": "count", "kind": "sessions", "ref": "pools"}),
    ] {
        let fake = Fake::steps(vec![records(args), api_is_working()]);
        let end = ask(&goal("is api working"), &fake, RunKind::Turn);
        assert_eq!(tool_outcomes(&end).first().copied(), Some("unknown_ref"));
    }
    // The final bank (must 4, 8): the call's own kind named as its ref
    // reads every record of that kind.
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "count", "kind": "pools", "ref": "pools"})),
        api_is_working(),
    ]);
    let end = ask(&goal("how many pools"), &fake, RunKind::Turn);
    assert_ne!(tool_outcomes(&end).first().copied(), Some("unknown_ref"));
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "world",
            serde_json::json!({"words": "api", "ref": "records"}),
        ),
        api_is_working(),
    ]);
    let end = ask(&goal("is api working"), &fake, RunKind::Turn);
    assert_eq!(tool_outcomes(&end).first().copied(), Some("unknown_ref"));
}

/// §3.5: an unknown tool, a tool not offered, bad arguments and an
/// unknown handle come back as structured errors the model can correct;
/// each counts against the error budget.
#[test]
fn errors_come_back_structured_and_count() {
    let fake = Fake::steps(vec![
        ScriptStep::Native(vec![ToolCallDraft {
            name: "delete_session".to_owned(),
            arguments: serde_json::json!({}),
        }]),
        records(serde_json::json!({"action": "find", "words": "api"})),
        records(serde_json::json!({"action": "delete", "words": "api"})),
        records(serde_json::json!({"action": "open", "ref": "r9"})),
        api_is_working(),
    ]);
    let end = ask(&goal("is api working"), &fake, RunKind::Turn);
    assert_answered(&end);
    let outcomes = tool_outcomes(&end);
    assert_eq!(outcomes, ["not_offered", "ok", "bad_args", "unknown_ref"]);
    assert_eq!(end.used.errors, 3);
    let told = &fake.requests.borrow()[3].prompt;
    assert!(told.contains("bad_args: `action`"), "{told}");
    // The error budget ends a run that keeps erring: two bad calls a step,
    // so the errors run out before three steps without progress do.
    let errs = Fake::steps(vec![ScriptStep::Native(vec![
        ToolCallDraft {
            name: "records".to_owned(),
            arguments: serde_json::json!({"action": "open", "ref": "r9"}),
        },
        ToolCallDraft {
            name: "records".to_owned(),
            arguments: serde_json::json!({"action": "open", "ref": "r8"}),
        },
    ])]);
    let end = ask(&goal("x"), &errs, RunKind::Sub);
    assert_eq!(end.outcome, Outcome::Budget(Reached::Errors));
    let end = ask(&goal("x"), &errs, RunKind::Turn);
    assert!(end.used.errors <= Budget::of(RunKind::Turn).errors);
    assert_eq!(ended_on(&end), super::resort::unanswered(BotLang::En));
}

/// §2.3.5: the same call a second time is answered from the step that
/// ran; a third time ends the run with the forced answer.
#[test]
fn a_repeated_call_is_answered_from_before_then_ends_the_run() {
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "web"})),
        records(serde_json::json!({"action": "find", "words": "web"})),
        web_asks(),
    ]);
    let end = ask(&goal("what does web need"), &fake, RunKind::Turn);
    let outcomes = tool_outcomes(&end);
    // 0.5.6: two steps with nothing new (web was given with the question,
    // what needs the user seeded by "need", then asked again) end the run.
    assert_eq!(outcomes, ["ok", "ok", "repeated"]);
    assert_eq!(end.steps[0].tool.as_deref(), Some("smart_context"));
    assert_answered(&end);
    // The forced step offered only the answer.
    let last = fake.requests.borrow().last().unwrap().clone();
    let offered: Vec<String> = last
        .tools
        .unwrap()
        .tools
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(offered, ["answer"]);
}

/// 0.5.6 (the coordinator's (d)): a read that brings back only what the
/// context already holds says so in its result, so the model answers.
#[test]
fn a_read_of_what_the_context_holds_says_so() {
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "web"})),
        web_asks(),
    ]);
    let end = ask(&goal("what does web need"), &fake, RunKind::Turn);
    assert_answered(&end);
    let told = &fake.requests.borrow()[1].prompt;
    assert!(told.contains("Already in your context"), "{told}");
    // A read that brings something new says nothing of the kind.
    let fresh = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "api"})),
        web_asks(),
    ]);
    let _ = ask(&goal("what does web need"), &fresh, RunKind::Turn);
    let told = &fresh.requests.borrow()[1].prompt;
    assert!(!told.contains("Already in your context"), "{told}");
}

/// The coordinator's ruling: what needs the user is a smart context
/// section ranked like every other (0.5.7: on the whole question, Home
/// adding to it), each record with its handle and why it came in (a step
/// What Bot looked at shows); a question it doesn't rank for gets one line
/// in brief, and its records stay context, never records checked.
#[test]
fn what_needs_the_user_is_seeded_by_words_or_home_with_handles() {
    let needs_line = format!(
        "What needs you now (read by code, complete): The session \u{201c}web\u{201d} [r1] is waiting on you. {} The account \u{201c}work\u{201d} [r2] runs low.",
        crate::features::bot::tools::tests::web_waited()
    );
    let fake = Fake::steps(vec![ScriptStep::Text("3+5 equals 8.".to_owned())]);
    let end = ask(&goal("what is 3+5"), &fake, RunKind::Turn);
    assert!(
        !fake.requests.borrow()[0]
            .prompt
            .contains("What needs you now (read by code")
    );
    assert_eq!(end.records_checked, 0);
    let fake = Fake::steps(vec![web_asks()]);
    let end = ask(&goal("what needs me"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    // 0.5.7 (P2): what finished in the last day follows the needs.
    assert!(
        told.contains(&format!(
            "{needs_line} (why: the question says \u{201c}needs\u{201d})\n  - finished in the last day: 1\n  - failed now: 0\n- Finished in the last day (1, newest first; 1 of them today): the session \u{201c}docs\u{201d} [r3] ("
        )),
        "{told}"
    );
    assert!(
        told.contains("). (why: the question says \u{201c}needs\u{201d})"),
        "{told}"
    );
    assert_eq!(tool_outcomes(&end).first().copied(), Some("ok"));
    assert_eq!(end.steps[0].tool.as_deref(), Some("smart_context"));
    assert_eq!(
        end.steps[0].line.args,
        ["the question says \u{201c}needs\u{201d}"]
    );
    // From Home: whole for a question about what waits ("anything for me
    // to look at?"), not at all for any other ("thx").
    let fake = Fake::steps(vec![web_asks()]);
    let end = ask(&home("anything for me to look at?"), &fake, RunKind::Turn);
    assert!(
        fake.requests.borrow()[0]
            .prompt
            .contains(&format!("{needs_line} (why: "))
            && fake.requests.borrow()[0]
                .prompt
                .contains("\n- Finished in the last day")
    );
    assert_eq!(end.steps[0].tool.as_deref(), Some("smart_context"));
    // The control run, must 11: what finished, asked in its own words,
    // gets the finished line. 0.5.11 (no keyword routing): its words never
    // cut the needs away; whatever ranks comes, with the count as data.
    let fake = Fake::steps(vec![web_asks()]);
    let _ = ask(&goal("what finished today?"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    assert!(
        told.contains("- Finished in the last day (1, newest first; 1 of them today): the session \u{201c}docs\u{201d} [r3] ("),
        "{told}"
    );
    let fake = Fake::steps(vec![web_asks()]);
    let _ = ask(&home("thx"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    assert!(!told.contains("What needs you now (read by code"), "{told}");
    assert!(!told.contains("wait on you now"), "{told}");
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "web"})),
        web_asks(),
    ]);
    let _ = ask(&goal("what is web up to?"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[1].prompt;
    assert!(!told.contains("What needs you now (read by code"), "{told}");
    assert!(told.contains(", needs you"), "{told}");
}

pub(super) const STUFF: &str = "whats up with my stuff";
const REMEMBERS: &str = "what do you remember about me?";
const NEEDS: &str = "what needs me";
pub(super) const ASIDES: [&str; 2] = ["thx", "what's a webhook"];

/// A fake embedding: the aside turns ([`ASIDES`]) beside the aside
/// lines, the work ones beside the work lines, every other text apart.
pub(super) fn aside_or_work(text: &str) -> crate::features::ai::engine::Embedding {
    crate::features::bot::fake_embeddings::aside_or_work(text, &ASIDES, &[STUFF, REMEMBERS, NEEDS])
}

/// The coordinator's ruling on must 43 ("whats up with my stuff" on Home
/// had no section and read nothing): when nothing ranks, the screen's own
/// summary comes in brief (on Home the needs line, then what finished:
/// the bank's must 43 rubric); a turn whose meaning is aside gets none, and neither does
/// one a section ranked for. The turn still runs the model's loop.
#[test]
fn the_screens_summary_comes_in_only_when_nothing_ranks() {
    let needs_line = format!(
        "What needs you now (read by code, complete): The session \u{201c}web\u{201d} [r1] is waiting on you. {} The account \u{201c}work\u{201d} [r2] runs low. (why: asked on Home, where it is the screen's summary)",
        crate::features::bot::tools::tests::web_waited()
    );
    let fake = Fake::steps(vec![web_asks()]).with_embedder(Box::new(aside_or_work));
    let end = ask(&home(STUFF), &fake, RunKind::Turn);
    let told = fake.requests.borrow()[0].prompt.clone();
    assert!(told.contains(&needs_line), "{told}");
    assert!(told.contains("Finished in the last day"), "{told}");
    assert!(
        !told.contains(crate::features::bot::ready::SHIPPED_HEAD),
        "{told}"
    );
    assert!(
        end.steps.iter().any(|s| s.line.key == "seeded_needs"),
        "What Bot looked at shows it"
    );
    assert!(
        end.steps.iter().any(|s| s.kind == Some(StepKind::Answer)),
        "the model still answers"
    );
    for aside in ASIDES {
        let fake = Fake::steps(vec![web_asks()]).with_embedder(Box::new(aside_or_work));
        let _ = ask(&home(aside), &fake, RunKind::Turn);
        let told = &fake.requests.borrow()[0].prompt;
        assert!(
            !told.contains("What needs you now (read by code"),
            "{aside}: {told}"
        );
    }
    // Off Home, nothing is the screen's summary.
    let fake = Fake::steps(vec![web_asks()]).with_embedder(Box::new(aside_or_work));
    let _ = ask(&goal(STUFF), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    assert!(!told.contains("What needs you now (read by code"), "{told}");
}

/// 0.5.11 (the 0.5.80 gate: "thx" read back the user's own work, and a
/// webhook's answer took a second sentence from the context): a turn whose
/// meaning is clearly aside says so as a data line and has its question
/// after the context; every section stays. A turn about the user's work
/// keeps the question before the context, with no such line.
#[test]
fn a_clearly_aside_turn_reads_its_question_last_with_every_section() {
    let first = |question: &str| {
        let fake = Fake::steps(vec![web_asks()]).with_embedder(Box::new(aside_or_work));
        let _ = ask(&goal(question), &fake, RunKind::Turn);
        fake.requests.borrow()[0].prompt.clone()
    };
    let aside = first(ASIDES[1]);
    assert!(aside.contains(super::prompt::ASIDE_READ), "{aside}");
    let question = aside.find("Question:").expect("the question");
    if let Some(context) = aside.find("<context>") {
        assert!(context < question, "{aside}");
    }
    let work = first(STUFF);
    assert!(!work.contains(super::prompt::ASIDE_READ), "{work}");
}

/// A section that ranks is the context: the screen's summary isn't added
/// beside it (Bot's memory asked on Home, which ranks a section: no needs line; the needs,
/// asked: whole, with what finished, once).
#[test]
fn a_question_a_section_ranks_for_gets_no_screen_summary() {
    let fake = Fake::steps(vec![web_asks()]).with_embedder(Box::new(aside_or_work));
    let end = ask(&home(REMEMBERS), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    let keys: Vec<&str> = end.steps.iter().map(|s| s.line.key).collect();
    assert!(
        keys.iter()
            .any(|k| k.starts_with("seeded_") && *k != "seeded_needs"),
        "a section ranked: {keys:?}"
    );
    assert!(!told.contains("What needs you now (read by code"), "{told}");
    let fake = Fake::steps(vec![web_asks()]).with_embedder(Box::new(aside_or_work));
    let _ = ask(&home(NEEDS), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    assert_eq!(
        told.matches("What needs you now (read by code").count(),
        1,
        "{told}"
    );
    assert!(!told.contains("the screen's summary"), "{told}");
    assert!(told.contains("Finished in the last day"), "{told}");
}

/// The final bank: "work just died" on a session that reached its limit
/// got no room, no reset and no Switch (must 16, 28): a record on the
/// screen at its limit brings the room, whatever the words rank. And
/// "anything I missed" never got the pull request merged that afternoon
/// (must 45): what shipped in the last day comes with what finished.
#[test]
fn a_record_at_its_limit_brings_the_room_and_what_shipped_joins_what_finished() {
    use crate::features::bot::dto::BotState;
    use crate::features::bot::tools::tests::post;
    let on = |state: BotState| {
        let mut fixture = Fixture::new();
        let mut world = (*fixture.world).clone();
        world.sessions[0].state = Some(state);
        let id = world.sessions[0].id.clone();
        fixture.world = std::sync::Arc::new(world);
        let goal = Goal {
            place: Place {
                screen: Some("Session".to_owned()),
                about: Some(Issued {
                    kind: RefKind::Session,
                    id,
                    name: "web".to_owned(),
                }),
                ..Place::default()
            },
            ..goal("work just died")
        };
        let fake = Fake::steps(vec![web_asks()]);
        let end = ask_in(&fixture, &goal, &fake, RunKind::Turn, true);
        (fake.requests.borrow()[0].prompt.clone(), end)
    };
    let (told, end) = on(BotState::Limit);
    assert!(
        told.contains("Accounts' room now (read by code, complete):"),
        "{told}"
    );
    assert!(
        told.contains("the session on your screen reached its limit"),
        "{told}"
    );
    assert!(end.steps.iter().any(|s| s.line.key == "seeded_room"));
    let (told, _) = on(BotState::Working);
    assert!(!told.contains("Accounts' room now"), "{told}");
    let mut fixture = Fixture::new();
    let mut merged = post("pr:57", "pr", "a pull request", 60 * 6);
    merged.facts.pr = Some(crate::features::feed::dto::FeedPrInfo {
        repo: "owner/web".to_owned(),
        number: 57,
        url: "https://example.test/pr/57".to_owned(),
        title: Some("Fix the login".to_owned()),
        state: Some("merged".to_owned()),
        ..crate::features::feed::dto::FeedPrInfo::default()
    });
    fixture.posts.push(merged);
    let fake = Fake::steps(vec![web_asks()]);
    let _ = ask_in(
        &fixture,
        &goal("anything I missed"),
        &fake,
        RunKind::Turn,
        true,
    );
    let told = &fake.requests.borrow()[0].prompt;
    assert!(
        told.contains("Pull requests on Home, newest first, and what shipped ("),
        "{told}"
    );
    assert!(told.contains(", merged (shipped) ("), "{told}");
    assert_eq!(told.matches("and what shipped (").count(), 1, "{told}");
}

/// The real-install check: "what needs me" read each account in its own
/// call and named both; the last read's list held one, and only that one
/// showed under the answer (from another screen the reads came the other
/// way round). The records a reply names show, whatever list came last.
#[test]
fn the_records_a_reply_names_show_whatever_list_came_last() {
    let all = || records(serde_json::json!({"action": "count", "kind": "accounts"}));
    let low =
        || records(serde_json::json!({"action": "find", "kind": "accounts", "state": "needs_you"}));
    for reads in [[all(), low()], [low(), all()]] {
        let [first, last] = reads;
        let fake = Fake::steps(vec![
            first,
            last,
            ScriptStep::Text(
                "Two accounts run low: \u{201c}work\u{201d} and \u{201c}team\u{201d}. Both used most of their window.".to_owned(),
            ),
        ]);
        let end = ask(&goal("which accounts"), &fake, RunKind::Turn);
        let Outcome::Answered(checked) = &end.outcome else {
            panic!("{:?} {:#?}", end.outcome, end.steps);
        };
        let mut shown: Vec<&str> = checked.rows.iter().map(|r| r.title.as_str()).collect();
        shown.sort_unstable();
        let read: Vec<usize> = end
            .steps
            .iter()
            .filter(|s| s.tool.as_deref() == Some("records"))
            .map(|s| s.refs.len())
            .collect();
        assert_eq!(shown, ["team", "work"], "rows read {read:?}");
    }
}

/// Runs 42 to 46: a read that finds nothing after one that answered
/// points back to it, so the model answers instead of pasting "Nothing
/// found." beside what it read.
#[test]
fn an_empty_read_after_an_answering_one_points_back() {
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "count", "kind": "sessions"})),
        records(serde_json::json!({"action": "find", "kind": "sessions", "state": "failed"})),
        ScriptStep::Text("You have 3 sessions.".to_owned()),
    ]);
    let _ = ask(&goal("how many sessions are there"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[2].prompt;
    assert!(
        told.contains("what you read earlier in this question"),
        "{told}"
    );
    let first = &fake.requests.borrow()[1].prompt;
    assert!(
        !first.contains("what you read earlier in this question"),
        "{first}"
    );
}

/// §2.3.3: long work that reaches its budget offers the background job on
/// a question (the card's plain line), and ends as a budget elsewhere.
#[test]
fn long_work_offers_the_background_job() {
    // Each step reads something new (another kind's count): progress,
    // never the no-progress stop.
    let kinds = crate::features::bot::tools::fixed::KINDS;
    let script: Vec<ScriptStep> = (0..20)
        .map(|i| {
            ScriptStep::call(
                "records",
                serde_json::json!({"action": "count", "kind": kinds[1 + i % (kinds.len() - 1)]}),
            )
        })
        .collect();
    let end = ask(
        &goal("go through every session"),
        &Fake::steps(script.clone()),
        RunKind::Turn,
    );
    assert_eq!(end.outcome, Outcome::OfferJob, "{:#?}", end.steps);
    assert_eq!(
        end.draft,
        Some(crate::features::ai::tools::ConfirmDraft::BackgroundJob)
    );
    assert_eq!(end.used.steps, Budget::of(RunKind::Turn).steps);
    let end = ask(
        &goal("go through every session"),
        &Fake::steps(script),
        RunKind::Sub,
    );
    assert!(
        matches!(end.outcome, Outcome::Budget(_)),
        "{:?}",
        end.outcome
    );
    assert!(end.used.steps <= Budget::of(RunKind::Sub).steps + 1);
}

/// §2.3.4: three steps in a row with nothing new end the run.
#[test]
fn no_progress_ends_the_run() {
    let fake = Fake::steps(vec![ScriptStep::Text("{}".to_owned())]);
    let end = ask(&goal("x"), &fake, RunKind::Sub);
    assert!(
        matches!(end.outcome, Outcome::Budget(_)),
        "{:?}",
        end.outcome
    );
    assert!(end.used.steps <= 4);
    // 0.5.7: a question never ends on a refusal box: Bot says it found
    // nothing.
    let end = ask(&goal("x"), &fake, RunKind::Turn);
    assert_eq!(ended_on(&end), super::resort::unanswered(BotLang::En));
}

/// §2.6: an answer citing a handle no tool gave, or stating a fact its
/// record doesn't hold, is never shown; `note` is not offered (0.5.6's
/// fixed set).
#[test]
fn an_unissued_handle_or_an_unheld_fact_is_never_shown() {
    let fake = Fake::steps(vec![ScriptStep::answer(
        &[("\u{201c}api\u{201d} is working.", &["r4"])],
        true,
    )]);
    let end = ask(&goal("is api working"), &fake, RunKind::Sub);
    // 0.5.7: the handle is a hint; the sentence names a session the run
    // was never given, so it is still never shown.
    assert_eq!(end.outcome, Outcome::Unchecked("ungrounded"));
    // 0.5.7: a question's never shown either, and no refusal box: Bot
    // says what it found (nothing here).
    let end = ask(&goal("is api working"), &fake, RunKind::Turn);
    assert_eq!(ended_on(&end), super::resort::unanswered(BotLang::En));
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "api"})),
        ScriptStep::call(
            "note",
            serde_json::json!({"text": "api failed its tests at 9", "refs": ["r1"]}),
        ),
        ScriptStep::answer(&[("\u{201c}api\u{201d} failed its tests.", &["r1"])], true),
    ]);
    let end = ask(&goal("did api fail"), &fake, RunKind::Turn);
    // The unheld fact is never said; what the run read is, as rows.
    // Bot v3 §3.6: the last resort, the records read as linked rows under
    // the neutral lead line, never a sentence code wrote about them.
    assert!(ends_on_found_rows(&end), "{:?}", end.outcome);
    let Outcome::Answered(found) = &end.outcome else {
        unreachable!()
    };
    assert_eq!(found.rows.len(), 1);
    assert_eq!(found.rows[0].title, "api");
    assert!(!end.steps.iter().any(|s| s.kind == Some(StepKind::Note)));
    assert!(tool_outcomes(&end).contains(&"not_offered"));
}

/// §2.4: the context is rebuilt every step: the last result whole, then
/// its code-written summary; the scratchpad shown as working notes.
#[test]
fn the_last_result_is_replaced_by_its_summary() {
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "api"})),
        records(serde_json::json!({"action": "count", "kind": "sessions"})),
        api_is_working(),
    ]);
    let end = ask(&goal("is api working"), &fake, RunKind::Turn);
    assert_answered(&end);
    let requests = fake.requests.borrow();
    assert!(requests[1].prompt.contains("Result of records"));
    assert!(
        requests[2]
            .prompt
            .contains("Earlier results, summarised by AI Juggler:")
    );
    assert!(
        requests[2]
            .prompt
            .contains("r1: session \u{201c}api\u{201d}")
    );
}

/// Stop, an engine failure and a small window end the run plainly.
#[test]
fn stop_failure_and_a_small_window() {
    let fixture = Fixture::new();
    let registry = register_all().unwrap();
    let stopped = stop();
    stopped.stop();
    let fake = Fake::steps(vec![records(
        serde_json::json!({"action": "count", "kind": "sessions"}),
    )]);
    let end = run(
        &cx(&fixture, &registry, &stopped, RunKind::Turn),
        &goal("x"),
        &fake,
        &mut NoSink,
    );
    assert_eq!(end.outcome, Outcome::Stopped);
    assert_eq!(fake.calls.get(), 0);
    let failing = Fake::steps(vec![ScriptStep::Fail(AiFailure::TimedOut)]);
    let end = ask(&goal("x"), &failing, RunKind::Turn);
    assert_eq!(end.outcome, Outcome::Failed(AiFailure::TimedOut));
    let small = Fake::steps(vec![records(
        serde_json::json!({"action": "count", "kind": "sessions"}),
    )])
    .with_window(2048);
    let end = ask(&goal("x"), &small, RunKind::Turn);
    assert_eq!(end.outcome, Outcome::NoRow);
    assert_eq!(small.calls.get(), 0);
}

/// ADR-0041: a background job's steps go in lane 4, capped at 192 output
/// tokens; a sub-agent's in lane 2; a question's by its own rule.
#[test]
fn each_run_kind_asks_in_its_lane() {
    let script = vec![
        records(serde_json::json!({"action": "count", "kind": "sessions"})),
        ScriptStep::answer(&[("Done.", &[])], false),
    ];
    let fake = Fake::steps(script.clone());
    let _ = ask(&goal("x"), &fake, RunKind::Background);
    assert!(
        fake.lanes
            .borrow()
            .iter()
            .all(|l| *l == Some(Lane::Background))
    );
    assert!(fake.requests.borrow().iter().all(|r| r.max_tokens <= 192));
    let fake = Fake::steps(script);
    let _ = ask(&goal("x"), &fake, RunKind::Sub);
    assert!(fake.lanes.borrow().iter().all(|l| *l == Some(Lane::Agent)));
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(48))]
    /// §11: no script makes a run exceed any budget.
    #[test]
    fn no_script_exceeds_a_budget(picks in proptest::collection::vec(0_u8..9, 1..40), sub in proptest::bool::ANY) {
        let script: Vec<ScriptStep> = picks
            .iter()
            .enumerate()
            .map(|(i, p)| match p {
                0 => records(serde_json::json!({"action": "find", "words": format!("q{i}")})),
                1 => records(serde_json::json!({"action": "open", "ref": "r1"})),
                2 => records(serde_json::json!({"action": "history"})),
                3 => ScriptStep::Text("garbage".to_owned()),
                4 => ScriptStep::call("nope", serde_json::json!({})),
                5 => ScriptStep::calls(&[
                    ("records", serde_json::json!({"action": "find", "words": format!("a{i}")})),
                    ("records", serde_json::json!({"action": "history"})),
                    ("world", serde_json::json!({"words": "web"})),
                ]),
                6 => ScriptStep::call("note", serde_json::json!({"text": format!("n{i}"), "refs": []})),
                7 => web_asks(),
                _ => ScriptStep::answer(&[("It is late.", &["r77"])], false),
            })
            .collect();
        let kind = if sub { RunKind::Sub } else { RunKind::Turn };
        let budget = Budget::of(kind);
        let end = ask(&goal("anything"), &Fake::steps(script), kind);
        proptest::prop_assert!(end.used.steps <= budget.steps + 1, "{:?}", end.used);
        proptest::prop_assert!(end.used.tools <= budget.tools + 6, "{:?}", end.used);
        proptest::prop_assert!(end.used.errors <= budget.errors + 3, "{:?}", end.used);
        proptest::prop_assert!(!matches!(end.outcome, Outcome::NoRow));
    }
}

/// §5: a sub-agent's context holds only its task and the refs passed,
/// never a word of the parent's question; its checked answer comes back
/// with its rows imported; Read tools only, one level deep, in lane 2.
#[test]
fn a_sub_agent_sees_only_its_task_and_returns_checked() {
    // 0.5.7: a sub-agent is offered once the run has read something.
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "kind": "sessions", "state": "failed"})),
        ScriptStep::call(
            "delegate",
            serde_json::json!({"task": "Read the session web and say its state.", "refs": []}),
        ),
        records(serde_json::json!({"action": "find", "words": "web"})),
        web_asks(),
        web_asks(),
    ]);
    // 0.5.7: an engine elsewhere (on this computer only when what it read
    // didn't fit one call).
    let end = ask_on(
        &goal("compare zebra and quokka in detail"),
        &fake,
        RunKind::Turn,
        false,
    );
    assert_answered(&end);
    let requests = fake.requests.borrow();
    for child in &requests[2..4] {
        assert!(
            !child.prompt.contains("zebra") && !child.prompt.contains("quokka"),
            "{}",
            child.prompt
        );
        assert!(child.prompt.contains("Task from Bot"));
        let offered: Vec<&str> = child
            .tools
            .as_ref()
            .unwrap()
            .tools
            .iter()
            .map(|t| t.name.as_str())
            .collect();
        assert!(
            !offered.contains(&"delegate") && !offered.contains(&"remember"),
            "{offered:?}"
        );
    }
    assert_eq!(fake.lanes.borrow()[2], Some(Lane::Agent));
    let sub = end
        .steps
        .iter()
        .find(|s| s.kind == Some(StepKind::Sub))
        .unwrap();
    assert_eq!(sub.outcome, "answered");
    assert_eq!(sub.refs, ["r1"]);
    assert_eq!(end.records_checked, 1);
}

/// §5: a sub-agent's answer that fails its check never climbs a level:
/// only the records it read come back.
#[test]
fn an_unverified_sub_agent_returns_its_refs_only() {
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "kind": "sessions", "state": "failed"})),
        ScriptStep::call(
            "delegate",
            serde_json::json!({"task": "Read api.", "refs": []}),
        ),
        records(serde_json::json!({"action": "find", "words": "api"})),
        ScriptStep::answer(
            &[("\u{201c}api\u{201d} deleted everything.", &["r1"])],
            true,
        ),
        ScriptStep::answer(
            &[("\u{201c}api\u{201d} deleted everything.", &["r1"])],
            true,
        ),
        api_is_working(),
    ]);
    let end = ask_on(&goal("what is api doing"), &fake, RunKind::Turn, false);
    let sub = end
        .steps
        .iter()
        .find(|s| s.kind == Some(StepKind::Sub))
        .unwrap();
    assert_ne!(sub.outcome, "answered");
    assert_eq!(sub.refs, ["r1"]);
    let parent_next = &fake.requests.borrow()[5];
    assert!(
        parent_next
            .prompt
            .contains("the sub-agent gave no checked answer")
    );
    assert!(!parent_next.prompt.contains("deleted everything"));
}

/// A question answered beside a number nothing gave, then `second`: the
/// run's fake (its requests) and the words shown.
/// 0.5.9 (the coordinator's ruling: only a provable fault is sent back;
/// advice the user didn't ask for is kept): a right answer beside a
/// number nothing gave.
const ADVISED: &str = "Paris is the capital of France. You have 4321 pools.";

fn advised_then(second: ScriptStep) -> (Fake, String) {
    let fake = Fake::steps(vec![ScriptStep::Text(ADVISED.to_owned()), second]);
    let end = ask(&goal("what is the capital of France"), &fake, RunKind::Turn);
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?} {:#?}", end.outcome, end.steps);
    };
    let said: Vec<&str> = checked.parts.iter().map(|p| p.text.as_str()).collect();
    (fake, said.join(" "))
}

/// 0.5.6 (the coordinator's ruling): a send-back quotes the model's own
/// draft and names the one thing to change, so the retry gives the same
/// answer without it instead of starting over. 0.5.9: advice the user
/// didn't ask for is kept, never sent back.
#[test]
fn a_send_back_quotes_the_draft_and_names_what_to_change() {
    let (fake, said) = advised_then(ScriptStep::Text(
        "Paris is the capital of France.".to_owned(),
    ));
    assert_eq!(said, "Paris is the capital of France.");
    let told = &fake.requests.borrow()[1].prompt;
    assert!(
        told.contains(&format!("Your draft: \u{201c}{ADVISED}\u{201d}"))
            && told.contains("The part to change: \u{201c}You have 4321 pools.\u{201d}")
            && told.contains("4321 is in nothing you were given or read")
            && told.contains("Write the same answer without that problem."),
        "{told}"
    );
    let advice = Fake::steps(vec![ScriptStep::Text(
        "3+5 equals 8. You may need to check it again.".to_owned(),
    )]);
    let end = ask(&goal("what is 3+5"), &advice, RunKind::Turn);
    assert_eq!(
        ended_on(&end),
        "3+5 equals 8. You may need to check it again."
    );
    assert_eq!(advice.requests.borrow().len(), 1);
}

/// 0.5.6 (the coordinator's rule: never no words when a checked answer
/// exists), 0.5.9 (a refused draft never ships): a retry that fails shows
/// the first draft's sentences that pass, its refused one dropped.
#[test]
fn a_failed_retry_shows_what_passes_never_the_refused_draft() {
    let (_, said) = advised_then(ScriptStep::Text("You have 977 sessions.".to_owned()));
    assert_eq!(said, "Paris is the capital of France.");
    assert_ne!(said, ADVISED);
    // A retry the engine fails ends the same way (run 43).
    let (_, said) = advised_then(ScriptStep::Fail(AiFailure::TimedOut));
    assert_eq!(said, "Paris is the capital of France.");
    // A first draft that fails an accuracy check is never the fallback.
    let wrong = Fake::steps(vec![
        ScriptStep::Text("You have 4321 pools. You may need to check them.".to_owned()),
        ScriptStep::Text("You have 977 pools.".to_owned()),
    ]);
    let end = ask(&goal("how many pools are there"), &wrong, RunKind::Turn);
    // Bot v3 §3.6: never code's own sentence for the count; with no pool
    // to show and no draft passing the hard checks, the one fixed line.
    assert_eq!(ended_on(&end), super::resort::unanswered(BotLang::En));
    assert!(!ended_on(&end).contains("4321") && !ended_on(&end).contains("977"));
    // The real-install check: a first draft that miscounts, then a true
    // one with a hedge shows the second whole (0.5.9: a hedge is kept).
    let second = Fake::steps(vec![
        ScriptStep::Text("You have 4321 pools.".to_owned()),
        ScriptStep::Text(
            "Short term, I keep this conversation. I can't confirm what else.".to_owned(),
        ),
    ]);
    let end = ask(&goal("whats in your memory"), &second, RunKind::Turn);
    match &end.outcome {
        Outcome::Answered(checked) => assert!(
            checked.parts[0].text.starts_with("Short term"),
            "{:?}",
            checked.parts
        ),
        other => panic!("{other:?} {:#?}", end.steps),
    }
    assert_eq!(end.steps.last().map(|s| s.outcome.as_str()), Some("answer"));
}

/// §4.2 (step 14): Apple's framework lets a native step reply in words
/// instead of a call; the words are read as `answer` with no record and
/// pass the general route's checks like any answer.
#[test]
fn a_native_plain_reply_is_read_as_a_checked_answer() {
    let fake = Fake::steps(vec![ScriptStep::Text("3+5 equals 8.".to_owned())]);
    let end = ask(&goal("what is 3+5"), &fake, RunKind::Turn);
    match &end.outcome {
        Outcome::Answered(checked) => {
            assert!(checked.general);
            assert_eq!(checked.parts[0].text, "3+5 equals 8.");
        }
        other => panic!("{other:?} {:#?}", end.steps),
    }
    assert_eq!(fake.calls.get(), 1);
}

/// Bot v3 §3.6: the run ended on the last resort with records: the
/// neutral lead line alone, over at least one linked row.
pub(super) fn ends_on_found_rows(end: &RunEnd) -> bool {
    matches!(&end.outcome, Outcome::Answered(checked)
        if checked.parts.len() == 1
            && checked.parts[0].text == super::resort::lead(BotLang::En)
            && !checked.rows.is_empty())
}

/// The words a run ends on (its outcome shown when not answered).
pub(super) fn ended_on(end: &RunEnd) -> String {
    match &end.outcome {
        Outcome::Answered(checked) => checked
            .parts
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
        other => panic!("{other:?} {:#?}", end.steps),
    }
}

/// 0.5.7 (Apple's `answer_not_alone`, three times on the 0.5.6 Nightly):
/// an answer written in the same step as a read, before its result, is
/// set aside and the read runs; the next step answers from the result.
#[test]
fn an_answer_beside_a_fresh_read_is_set_aside() {
    let fake = Fake::steps(vec![
        ScriptStep::calls(&[
            (
                "records",
                serde_json::json!({"action": "find", "words": "api"}),
            ),
            (
                "answer",
                serde_json::json!({"sentences": [{"text": "\u{201c}api\u{201d} is gone.", "refs": []}], "about_their_work": true}),
            ),
        ]),
        api_is_working(),
    ]);
    let end = ask(&goal("is api working"), &fake, RunKind::Turn);
    assert_eq!(ended_on(&end), "\u{201c}api\u{201d} is working.");
    assert_eq!(fake.calls.get(), 2);
    assert!(
        fake.requests.borrow()[1].prompt.contains("set aside"),
        "{}",
        fake.requests.borrow()[1].prompt
    );
}

/// 0.5.7: a failed check goes back naming the exact phrase and why; a
/// rewrite that still fails shows the sentences that pass, never a
/// refusal box. 0.5.10 (run 10): its refused claim said again ends on
/// code's own lines instead (`refused`), so the rewrite here fails anew.
#[test]
fn a_failed_rewrite_shows_the_sentences_that_pass() {
    let acted = ScriptStep::answer(
        &[
            ("\u{201c}api\u{201d} is working.", &["r1"]),
            ("I restarted \u{201c}api\u{201d}.", &["r1"]),
        ],
        true,
    );
    let again = ScriptStep::answer(
        &[
            ("\u{201c}api\u{201d} is working.", &["r1"]),
            ("I'll pause it for you when it finishes.", &["r1"]),
        ],
        true,
    );
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "api"})),
        acted,
        again,
    ]);
    let end = ask(&goal("is api working"), &fake, RunKind::Turn);
    assert_eq!(ended_on(&end), "\u{201c}api\u{201d} is working.");
    let Outcome::Answered(passing) = &end.outcome else {
        unreachable!()
    };
    assert_eq!(passing.rows.len(), 1, "its record a linked row");
    let told = &fake.requests.borrow()[2].prompt;
    assert!(
        told.contains("The part to change: \u{201c}i restarted\u{201d}")
            || told.contains("The part to change: \u{201c}I restarted"),
        "{told}"
    );
    assert_eq!(
        end.steps.last().map(|s| s.outcome.as_str()),
        Some("answer_passing")
    );
}

/// 0.5.7 (must 43 and 44, the coordinator's ruling): a draft that only
/// asks the user what they mean, before anything was read, goes back once
/// to read first; the next steps read and answer. P1 (must 5, 6, 30, 37):
/// after a read it goes back too, to say what the read shows; the forced
/// last step ends on what was found, and on the question back only when
/// nothing was found at all.
#[test]
fn a_question_back_before_any_read_goes_back_to_read_first() {
    let asked =
        || ScriptStep::Text("I'm not sure what you mean \u{2014} can you say more?".to_owned());
    let fake = Fake::steps(vec![
        asked(),
        records(serde_json::json!({"action": "find", "words": "web"})),
        web_asks(),
    ]);
    let end = ask(&goal("whats up with my stuff"), &fake, RunKind::Turn);
    assert_eq!(ended_on(&end), "\u{201c}web\u{201d} asks you.");
    let told = &fake.requests.borrow()[1].prompt;
    assert!(
        told.contains("read what you can first (what needs the user, their sessions)"),
        "{told}"
    );
    assert!(
        end.steps.iter().any(|s| s.outcome == "read_first"),
        "{:#?}",
        end.steps
    );

    // A question back after a read goes back to say what the read shows.
    let read = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "web"})),
        asked(),
        web_asks(),
    ]);
    let end = ask(&goal("whats up with my stuff"), &read, RunKind::Turn);
    assert_eq!(ended_on(&end), "\u{201c}web\u{201d} asks you.");
    assert!(end.steps.iter().any(|s| s.outcome == "asked_back"));
    let told = &read.requests.borrow()[2].prompt;
    assert!(told.contains("but what you read bears on it"), "{told}");

    // Asked back twice after a read: the forced step ends on what was
    // found, never on the question back.
    let read_twice = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "web"})),
        asked(),
        asked(),
    ]);
    let end = ask(&goal("whats up with my stuff"), &read_twice, RunKind::Turn);
    assert!(!ended_on(&end).contains("say more"), "{:#?}", end.steps);
    let Outcome::Answered(found) = &end.outcome else {
        unreachable!()
    };
    assert!(!found.rows.is_empty(), "what was found, as rows");

    // Asked back twice with nothing read and nothing found: never the
    // refused question (0.5.9); Bot v3 §3.6: the one fixed line that Bot
    // couldn't answer, never a reply code picked by the question's words.
    let twice = Fake::steps(vec![asked(), asked()]);
    let end = ask(&goal("whats up with my stuff"), &twice, RunKind::Turn);
    assert_eq!(
        ended_on(&end),
        super::resort::unanswered(BotLang::En),
        "{:#?}",
        end.steps
    );
    assert_eq!(
        end.steps.last().map(|s| s.outcome.as_str()),
        Some("answer_none")
    );
}

/// 0.5.7 (P1, must 33: "I'm not sure what you mean by “codex” — can you
/// clarify which account? … ChatGPT Plus has 45% left."): a question back
/// before an answer goes; the answer stands.
#[test]
fn a_question_back_before_an_answer_is_left_out() {
    let fake = Fake::steps(vec![ScriptStep::Text(
        "I'm not sure what you mean by \u{201c}codex\u{201d} \u{2014} can you clarify which account? You have 2 sessions."
            .to_owned(),
    )]);
    let end = ask(&goal("and codex?"), &fake, RunKind::Turn);
    assert_eq!(ended_on(&end), "You have 2 sessions.");
}

/// 0.5.7 (the coordinator's ruling on must 43 and 45): a find with a state
/// whose words match nothing brings back that state's records and says the
/// words matched nothing (0.5.11: words naming no record name nothing, so
/// the state alone decides); a ref written with brackets or quotes is the
/// record it names.
#[test]
fn a_state_find_never_comes_back_empty_and_bracketed_refs_resolve() {
    let fake = Fake::steps(vec![
        records(
            serde_json::json!({"action": "find", "kind": "records", "state": "needs_you", "words": "stuff"}),
        ),
        ScriptStep::answer(&[("\u{201c}web\u{201d} asks you.", &["[r1]"])], true),
    ]);
    let end = ask(&goal("whats up with my stuff"), &fake, RunKind::Turn);
    assert_eq!(
        ended_on(&end),
        "\u{201c}web\u{201d} asks you.",
        "{:#?}",
        end.steps
    );
    let shown = &fake.requests.borrow()[1].prompt;
    // 0.5.11: words naming no record are said so; the state decides.
    assert!(shown.contains("words naming no record: 'stuff'"), "{shown}");
    assert!(
        shown.contains("r1: session \u{201c}web\u{201d}, asks you"),
        "{shown}"
    );
    let refs = crate::features::ai::tools::refs::bare;
    assert_eq!(refs(" [r4] "), "r4");
    assert_eq!(refs("'r4'"), "r4");
    assert_eq!(refs("\u{201c}@1\u{201d}"), "@1");
}

/// 0.5.7 (must 24): saying nothing was spent rests on a spend read; with
/// none this run the draft goes back unread, naming spend. After a spend
/// read it stands.
/// 0.5.7: a name no record has exactly but one is near ("teams" for the
/// account "team") is never a bare refusal: the next step is told the
/// candidates with the handles the run issued, and a name a record has
/// reads it.
#[test]
fn a_near_name_offers_its_records_by_handle() {
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "usage", "kind": "accounts", "ref": "teams"})),
        ScriptStep::Text("Team has room.".to_owned()),
    ]);
    let end = ask(&goal("room on teams?"), &fake, RunKind::Turn);
    assert!(
        end.steps.iter().any(|s| s.outcome == "unknown_ref"),
        "{:#?}",
        end.steps
    );
    let told = &fake.requests.borrow()[1].prompt;
    assert!(
        told.contains(
            "pick one of these by its handle and call again: r1 (account \u{201c}team\u{201d})"
        ),
        "{told}"
    );
    assert!(!told.contains("'teams'"), "{told}");
    let named = Fake::steps(vec![
        records(serde_json::json!({"action": "usage", "kind": "accounts", "ref": "Team"})),
        ScriptStep::Text("Team has room.".to_owned()),
    ]);
    let end = ask(&goal("room on team?"), &named, RunKind::Turn);
    assert!(
        !end.steps.iter().any(|s| s.outcome == "unknown_ref"),
        "{:#?}",
        end.steps
    );
}

/// 0.5.7 ship bar (P20: a count refused, then "There are 0 sessions on
/// birch this week."): a zero said after a refused read, none empty, goes
/// back unread; after a read that came back empty it stands.
#[test]
fn a_zero_off_a_refused_read_goes_back_unread() {
    let zero = || ScriptStep::Text("There are 0 sessions on birch this week.".to_owned());
    let refused =
        || records(serde_json::json!({"action": "count", "kind": "sessions", "ref": "r77"}));
    let fake = Fake::steps(vec![refused(), zero(), zero(), zero()]);
    let end = ask(
        &goal("how many sessions on birch this week"),
        &fake,
        RunKind::Turn,
    );
    assert!(
        end.steps.iter().any(|s| s.outcome == "unread"),
        "{:#?}",
        end.steps
    );
    if let Outcome::Answered(checked) = &end.outcome {
        assert!(
            checked.parts.iter().all(|p| !p.text.contains("0 sessions")),
            "{:#?}",
            checked.parts
        );
    }
}

#[test]
fn saying_nothing_was_spent_without_a_spend_read_goes_back_unread() {
    let none = || ScriptStep::Text("You haven't spent any money this month.".to_owned());
    let fake = Fake::steps(vec![
        none(),
        records(serde_json::json!({"action": "find", "words": "web"})),
        web_asks(),
    ]);
    let end = ask(
        &goal("how much have I spent this month?"),
        &fake,
        RunKind::Turn,
    );
    assert!(
        end.steps.iter().any(|s| s.outcome == "unread"),
        "{:#?}",
        end.steps
    );
    let told = &fake.requests.borrow()[1].prompt;
    assert!(told.contains("spend"), "{told}");

    let read = Fake::steps(vec![
        records(serde_json::json!({"action": "spend", "kind": "accounts"})),
        none(),
    ]);
    let end = ask(
        &goal("how much have I spent this month?"),
        &read,
        RunKind::Turn,
    );
    assert!(
        !end.steps.iter().any(|s| s.outcome == "unread"),
        "{:#?}",
        end.steps
    );

    // The final-tip bank (maya 24 Bot): a usage read, then the claim on
    // every draft; the forced last step never shows it.
    let usage = || records(serde_json::json!({"action": "usage", "kind": "accounts"}));
    let stuck = Fake::steps(vec![usage(), none(), none(), none()]);
    let end = ask(
        &goal("how much have I spent this month?"),
        &stuck,
        RunKind::Turn,
    );
    if let Outcome::Answered(checked) = &end.outcome {
        assert!(
            checked
                .parts
                .iter()
                .all(|p| !p.text.contains("haven't spent")),
            "{:#?}",
            checked.parts
        );
    }
}

/// P4 (Sam: "How many pools?"): a total nothing gave goes back; the retry
/// after the model's find, saying the pools it found and their names,
/// stands whole, never cut.
#[test]
fn a_retry_said_as_code_counted_it_stands_whole() {
    use crate::features::bot::world::empty_row;
    let auto = |name: &str| {
        let mut row = empty_row(BotRowKind::Pool, name.to_owned(), name.to_owned());
        row.made_by_app = true;
        row
    };
    let fixture = Fixture {
        world: std::sync::Arc::new(crate::features::bot::world::World {
            pools: vec![
                auto("plant-swap \u{b7} all sessions"),
                auto("wedding-site \u{b7} all sessions"),
            ],
            ..crate::features::bot::tools::tests::world()
        }),
        ..Fixture::new()
    };
    // 0.5.11 (no keyword routing): the pools are the model's find, never
    // a listing the word "pools" brings in.
    let fake = Fake::steps(vec![
        ScriptStep::Text("You have 4321 pools.".to_owned()),
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "find", "kind": "pools", "state": "any"}),
        ),
        ScriptStep::answer(
            &[(
                "AI Juggler made 2 project pools automatically, on Pools: \u{201c}plant-swap \u{b7} all sessions\u{201d} and \u{201c}wedding-site \u{b7} all sessions\u{201d}.",
                &["r2", "r3"],
            )],
            true,
        ),
    ]);
    let registry = register_all().unwrap();
    let stop = stop();
    let end = run(
        &cx(&fixture, &registry, &stop, RunKind::Turn),
        &goal("How many pools?"),
        &fake,
        &mut NoSink,
    );
    let said = ended_on(&end);
    assert!(
        said.contains("made 2 project pools"),
        "{said} {:#?}",
        end.steps
    );
    assert!(said.contains("wedding-site \u{b7} all sessions"), "{said}");
}
