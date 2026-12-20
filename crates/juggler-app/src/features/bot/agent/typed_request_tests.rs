//! 0.5.11 (no keyword routing, `docs/design/bot-north-star.md` §4): what
//! the question's words once chose in code reaches the model instead, in
//! the first request: the tools' typed arguments (a find's time and listed
//! choice, a watch's condition fields, a report time, a memory's kind) and
//! the facts the smart context holds as data lines.

#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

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
