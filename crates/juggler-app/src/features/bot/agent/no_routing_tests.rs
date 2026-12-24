//! 0.5.11 (no keyword routing, `docs/design/bot-north-star.md` §4,
//! removal steps 4 to 9): the question's words never choose a context
//! section, a cut, a path or a reply. Each test asks with and without the
//! word that used to choose, and finds the same context, apart from what
//! retrieval ranks.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use crate::features::ai::engine::Request;
use crate::features::bot::fake::Fake;
use crate::features::bot::personas::bank::Screen;

/// The first request for `question` on `persona`'s fixture, from Home.
fn first_request(persona: &str, question: &str) -> Request {
    let fx = crate::features::bot::personas::fixture(persona).unwrap();
    Fake::new().first_request_on(&fx, &Screen::Home, question)
}

/// The `<counts>` block's lines of `request`.
fn counts(request: &Request) -> String {
    let all = format!("{}\n{}", request.instructions, request.prompt);
    super::request_shape_tests::block(&all, super::asked::COUNTS, super::asked::COUNTS_END)
        .unwrap_or_default()
        .to_owned()
}

/// Step 4: a kind's word brings in no listing of it, no "Asked about"
/// line, and no zero count on the card: "list my pools" and "list my
/// things" get the same card, and neither a kind's complete listing
/// (the model's own `records(find)` result is the listing).
#[test]
fn a_kind_word_chooses_no_section() {
    let pools = first_request("maya", "list my pools");
    let things = first_request("maya", "list my things");
    for request in [&pools, &things] {
        let all = format!("{}\n{}", request.instructions, request.prompt);
        assert!(!all.contains("Asked about:"), "{all}");
        assert!(!all.contains("Every one of your "), "{all}");
    }
    assert_eq!(counts(&pools), counts(&things));
    // A kind with none is never on the card, said or not.
    let watches = first_request("maya", "how many watches do I have");
    let card = counts(&watches);
    assert!(
        !card.split(" \u{b7} ").any(|part| part.ends_with(" 0")),
        "{card}"
    );
}

/// Step 4: a follow-up is ranked by the meaning of the question and the
/// exchange before it, never kept to a subject by its words.
#[test]
fn a_follow_up_ranks_with_the_last_exchange() {
    let mut goal = super::Goal {
        question: "how often this week?".to_owned(),
        ..super::Goal::default()
    };
    assert_eq!(super::ranked_text(&goal), "how often this week?");
    goal.thread.recent = vec![
        ("older".to_owned(), "older answer".to_owned()),
        (
            "did Work hit its limit?".to_owned(),
            "Work hit its limit at 3:10 PM.".to_owned(),
        ),
    ];
    goal.thread.current = vec![true, true];
    assert_eq!(
        super::ranked_text(&goal),
        "how often this week?\ndid Work hit its limit?\nWork hit its limit at 3:10 PM."
    );
    // 0.5.11: an exchange of an older sitting, or the same question, never
    // joins (`talked::Thread::current`).
    goal.thread.current = vec![true, false];
    assert_eq!(super::ranked_text(&goal), "how often this week?");
}

/// Step 5: the words never cut or switch the context. "What finished
/// today" keeps the needs line, with "finished in the last day: N" as an
/// item (no "Nothing finished" sentence by code); a clock time said about
/// the reports only adds (the coordinator's ruling, 0.5.11: retrieval may
/// add, never route): the data line of what was written then, every
/// line of the reports feature kept, and no answer sentence ("isn't one
/// of the set report times, so …"); a how-to keeps every action ranked,
/// each saying what it makes.
#[test]
fn the_words_never_cut_or_switch_the_context() {
    let finished = first_request("maya", "what finished today");
    let prompt = &finished.prompt;
    assert!(prompt.contains("finished in the last day: "), "{prompt}");
    // 0.5.11 (the gate, must 12 on the long-running fixture): how many
    // failed beside it, 0 saying none did.
    assert!(prompt.contains("failed now: 0"), "{prompt}");
    let failed = first_request("devon", "what failed?");
    assert!(failed.prompt.contains("failed now: 1"), "{}", failed.prompt);
    assert!(
        !prompt.contains("Nothing finished in the last day"),
        "{prompt}"
    );
    let report = first_request("rosa", "why did I get a report at 7:40");
    let prompt = &report.prompt;
    assert!(prompt.contains("No report was written at 7:40"), "{prompt}");
    // The gate's 0.5.51 run: what else posts one, in the same line.
    assert!(
        prompt.contains("a report also comes outside them when something important happens"),
        "{prompt}"
    );
    assert!(prompt.contains("Set report times: "), "{prompt}");
    assert!(!prompt.contains("set report times, so"), "{prompt}");
    let pool = first_request("maya", "How do I add a pool?");
    let prompt = &pool.prompt;
    assert!(prompt.contains("makes=pools"), "{prompt}");
}

/// Step 6: no aside path. Two turns read as asides by their meaning, one
/// with the keeping words and one without, get the same context sections:
/// no "About Bot itself:" card, the records kept; no word exempts a turn
/// and no meaning strips one. (0.5.11: a clearly aside meaning may move
/// the question after the context; the sections stay the same.)
#[test]
fn no_word_or_meaning_sets_a_turn_aside() {
    use super::budget::RunKind;
    use super::tests::{ask, goal, web_asks};
    const TURNS: [&str; 2] = ["remember that web matters most", "web matters most"];
    let sections = |question: &str| {
        let fake = Fake::steps(vec![web_asks()]).with_embedder(Box::new(|text: &str| {
            crate::features::bot::fake_embeddings::aside_or_work(text, &TURNS, &[])
        }));
        let _ = ask(&goal(question), &fake, RunKind::Turn);
        let prompt = fake.requests.borrow()[0].prompt.clone();
        assert!(
            !prompt.contains("About Bot itself:"),
            "{question}: {prompt}"
        );
        prompt
            .lines()
            .filter(|l| l.starts_with('<') && l.ends_with('>'))
            .map(str::to_owned)
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(sections(TURNS[0]), sections(TURNS[1]));
}

/// Step 7: the reply paths read the kinds the model's own calls asked
/// for, never the question's kind words. Asked about pools, the model
/// finds sessions and its drafts claim an act twice: the last resort
/// links the sessions it read (the run's `queried_kinds`), not nothing for
/// the word "pools".
#[test]
fn the_last_resort_shows_the_kinds_the_model_read() {
    use super::budget::RunKind;
    use super::tests::{ask, goal};
    use crate::features::bot::fake::ScriptStep;
    let claim = || ScriptStep::Text("I stopped \u{201c}api\u{201d} for you.".to_owned());
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "find", "kind": "sessions", "state": "any"}),
        ),
        claim(),
        claim(),
    ]);
    let end = ask(&goal("list my pools"), &fake, RunKind::Turn);
    assert_eq!(
        end.queried_kinds.iter().map(|q| q.kind).collect::<Vec<_>>(),
        [crate::features::ai::kinds::Kind::Session]
    );
    let super::Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?}", end.outcome);
    };
    assert!(!checked.rows.is_empty(), "{checked:?}");
    assert!(
        checked
            .rows
            .iter()
            .all(|r| r.kind == crate::features::bot::dto::BotRowKind::Session),
        "{checked:?}"
    );
}

/// Step 8: a memory's kind is the model's `remember` `kind`, never cue
/// words: "call web the shop agent" and "web matters most", kept with no
/// kind, are notes.
#[test]
fn a_memory_s_kind_is_never_read_from_cue_words() {
    use crate::features::bot::dto::BotRowKind;
    use crate::features::bot::world::tests_support::row;
    let mut world = crate::features::bot::world::World::default();
    world.sessions.push(row(BotRowKind::Session, "web", None));
    for said in ["call web the shop agent", "web matters most"] {
        let key = crate::features::bot::memory::key_for(&world, said);
        assert!(key.starts_with("note:"), "{said}: {key}");
    }
}

/// Step 9: the question module Bot's code may use holds no free-text
/// reader and no cue list; the reader ⌘K's Search needs is Search's own
/// private module, so nothing in Bot's loop can read a question's kind,
/// state or time from its words.
#[test]
fn bot_s_question_module_reads_no_cue_words() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/features/bot");
    let question = std::fs::read_to_string(root.join("question.rs")).unwrap();
    for gone in [
        "fn read(",
        "STATE_CUES",
        "ACCOUNT_WORDS",
        "USAGE_WORDS",
        "ORDER_WORDS",
        "REMEMBER",
        "fn kinds_of(",
        "fn asks_list(",
        "fn asks_count(",
    ] {
        assert!(!question.contains(gone), "question.rs still has {gone}");
    }
    let search = std::fs::read_to_string(root.join("search.rs")).unwrap();
    assert!(search.contains("\nmod reader;"), "the reader is private");
}

/// 0.5.11 (the gate, must 85 and 80): the card names the kinds with none
/// once, on its last line, whatever is asked ("how many moves" and "how
/// are things" get the same card), and the projects by name, with that
/// a project never has a state of its own.
#[test]
fn the_card_names_the_kinds_with_none_and_the_projects_alike_for_every_question() {
    let moves = counts(&first_request("longrun", "how many moves are there"));
    let things = counts(&first_request("longrun", "how are things"));
    assert_eq!(moves, things);
    let none = moves
        .lines()
        .find(|l| l.starts_with("none: "))
        .unwrap_or_else(|| panic!("{moves}"));
    assert!(none.contains("moves"), "{moves}");
    assert!(moves.contains("projects 5 ("), "{moves}");
    assert!(
        moves.contains("a project never has a state of its own"),
        "{moves}"
    );
}

/// 0.5.11 (the gate, must 53): an action done on the kind of the record
/// the question names comes first ("Open its page" on the Account's card
/// for "open my personal max"); the others stay, only reordered.
#[test]
fn the_actions_on_the_named_records_kind_come_first() {
    let request = first_request("maya", "open my personal max");
    let prompt = &request.prompt;
    let card = prompt
        .find("on the account's card on Accounts")
        .unwrap_or_else(|| panic!("{prompt}"));
    if let Some(session) = prompt.find("\u{201c}Open its page\u{201d} in the session's menu") {
        assert!(card < session, "{prompt}");
    }
}

/// 0.5.11 (the 0.5.80 gate: "thx" read back the user's own work, and a
/// webhook's answer took a second sentence from the context): a turn whose
/// meaning is clearly aside says so as a data line and has its question
/// after the context; every section stays. A turn about the user's work
/// keeps the question before the context, with no such line.
#[test]
fn a_clearly_aside_turn_reads_its_question_last_with_every_section() {
    use super::budget::RunKind;
    use super::tests::{ASIDES, STUFF, aside_or_work, ask, goal, web_asks};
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
