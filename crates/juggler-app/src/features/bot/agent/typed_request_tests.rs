//! 0.5.11 (no keyword routing, `docs/design/bot-north-star.md` §4): what
//! the question's words once chose in code reaches the model instead, in
//! the first request: the tools' typed arguments (a find's time and listed
//! choice, a watch's condition fields, a report time, a memory's kind) and
//! the facts the smart context holds as data lines.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "a test: a failed step fails the test"
)]

use crate::features::bot::fake::Fake;
use crate::features::bot::personas::bank::Screen;

/// The first request for `question` on `persona`'s fixture, from Home.
fn first_request(persona: &str, question: &str) -> crate::features::ai::engine::Request {
    let fx = crate::features::bot::personas::fixture(persona).unwrap();
    Fake::new().first_request_on(&fx, &Screen::Home, question)
}

/// The offered tool `name`'s argument shape, as text.
fn args_of(request: &crate::features::ai::engine::Request, name: &str) -> String {
    let offer = request.tools.as_ref().unwrap();
    let tool = offer.tools.iter().find(|t| t.name == name).unwrap();
    tool.args.to_string()
}

/// Each typed argument is offered, by name in the tools' lines and with
/// its values in the shapes.
#[test]
fn the_typed_arguments_reach_the_request() {
    let request = first_request("maya", "what's going on this week");
    for (line, words) in [
        ("- records(", &["since", "listed"][..]),
        ("- draft(", &["code", "amount"][..]),
        ("- about_bot(", &["at"][..]),
    ] {
        let at = request.instructions.find(line).unwrap();
        let said = &request.instructions[at..];
        let said = &said[..said.find('\n').unwrap_or(said.len())];
        for word in words {
            assert!(said.contains(word), "{word} in {said}");
        }
    }
    let records = args_of(&request, "records");
    for value in ["\"open\"", "\"this_week\"", "\"listed\""] {
        assert!(records.contains(value), "{value} in {records}");
    }
    let draft = args_of(&request, "draft");
    assert!(
        draft.contains("\"runway_below\"") && draft.contains("\"stuck\""),
        "{draft}"
    );
    let remember = args_of(&request, "remember");
    for value in ["\"alias\"", "\"focus\"", "\"note\""] {
        assert!(remember.contains(value), "{value} in {remember}");
    }
}

/// The world line in `request`'s prompt or instructions that holds
/// `needle`, with its indented items.
fn line_with(request: &crate::features::ai::engine::Request, needle: &str) -> String {
    let all = format!("{}\n{}", request.instructions, request.prompt);
    let at = all.find(needle).unwrap_or_else(|| {
        panic!("no {needle} in\n{all}");
    });
    let start = all[..at].rfind("\n- ").map_or(0, |i| i + 1);
    let rest = &all[start..];
    let end = rest[1..].find("\n- ").map_or(rest.len(), |i| i + 1);
    rest[..end].to_owned()
}

/// Step 2: the facts the words once supplied are in the context as data
/// lines: what finished beside the needs, what AI Juggler doesn't
/// record, the reports' set times, what an action is done on and makes.
#[test]
fn the_facts_the_words_supplied_are_data_lines() {
    let needs = first_request("maya", "anything for me to look at?");
    let line = line_with(&needs, "finished in the last day: ");
    assert!(line.contains("(why: "), "{line}");
    let tests = first_request("maya", "how long did the tests take in the web session?");
    let line = line_with(&tests, "Not recorded: how long tests take.");
    assert!(
        line.contains("Not recorded: who wrote which code."),
        "{line}"
    );
    assert!(!line.contains(" is changed "), "{line}");
    let at = first_request("maya", "why did I get a report at 7:40?");
    let line = line_with(&at, "Set report times: ");
    assert!(line.contains("Report days: "), "{line}");
    // Offline the actions rank by their words alone ("add" is too short
    // to be one); "new pool" is the control's own phrase.
    let pool = first_request("maya", "how do I make a new pool?");
    let line = line_with(&pool, crate::features::bot::abilities::LINE_HEAD);
    assert!(line.contains("on=none, makes=pools"), "{line}");
}
