//! Bot v3 §3.1 and §3.4 (slices 3 and 4), measured: the first step's
//! request on the 4K Apple row, for persona fixtures asked from Home. The
//! instructions at most 450 tokens and the tools 350; the `<user>` block
//! always there, about 250, with what the user told Bot (marked as theirs)
//! and what Bot noticed; `<screen>` about 120 and `<now>` about 40 (at most 50); the
//! smart context (`<context>`) taking the room the others leave; no count
//! of 0 the question didn't ask about; no fact line joined by "; ".
//!
//! The sizes are printed (`--no-capture`) for the evidence.

#![allow(
    clippy::unwrap_used,
    clippy::print_stderr,
    reason = "a test: a failed step fails the test; the sizes are its evidence"
)]

use crate::features::ai::run::estimate;
use crate::features::bot::commands::bot_ask_with;
use crate::features::bot::dto::BotAskInput;
use crate::features::bot::fake::Fake;
use crate::features::bot::personas::bank::Screen;
use crate::features::bot::user_card::{NOTICED_LEAD, TOLD_LEAD};

/// The tools' heading, where the request's instructions part ends.
const TOOLS_HEAD: &str = "\n\nTools you may call this step:";
/// The counts card's heading.
const CARD_HEAD: &str = "What AI Juggler holds now, counted by code";

/// The text between `open` and `close` in `prompt` (tags left out).
fn block<'p>(prompt: &'p str, open: &str, close: &str) -> Option<&'p str> {
    let start = prompt.find(open)? + open.len();
    let end = prompt[start..].find(close)? + start;
    Some(&prompt[start..end])
}

/// `line` with what its quotation marks hold left out (a record's own
/// name may hold anything).
fn unquoted(line: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in line.chars() {
        match c {
            '\u{201c}' => inside = true,
            '\u{201d}' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

/// The first request for `question` on `persona`'s fixture (asked from
/// Home, on the 4K row), with `told` kept first when given.
fn first_request(
    persona: &str,
    question: &str,
    told: Option<&str>,
) -> crate::features::ai::engine::Request {
    let fx = crate::features::bot::personas::fixture(persona).unwrap();
    if let Some(words) = told {
        let world = crate::features::bot::world::gather(&fx.state).unwrap();
        crate::features::bot::memory::remember(&fx.state, &world, words, "t-shape")
            .unwrap()
            .unwrap();
    }
    let fake = Fake::new();
    assert_eq!(fake.window, 4096);
    let input = BotAskInput {
        here: Some(crate::features::bot::personas::here_of(&fx, &Screen::Home)),
        ..BotAskInput::asking(question)
    };
    let _ = bot_ask_with(&fx.state, &input, &fake).unwrap();
    fake.requests.borrow()[0].clone()
}

#[test]
fn the_first_request_has_bot_v3s_shape_on_the_4k_row() {
    let cases = [
        ("maya", "what do you know about me", None),
        ("maya", "how are things", None),
        (
            "maintainer",
            "what do you know about me",
            Some("remember I review pull requests in the morning"),
        ),
    ];
    for (persona, question, told) in cases {
        let request = first_request(persona, question, told);
        let at = |what: &str| format!("{persona}, \u{201c}{question}\u{201d}: {what}");
        let (instructions, tools) = request
            .instructions
            .split_once(TOOLS_HEAD)
            .unwrap_or((request.instructions.as_str(), ""));
        // Apple's engine takes the tools natively, never shown `answer`
        // (`protocol::shown`): the fake's JSON protocol lists it too.
        let tools = tools
            .lines()
            .filter(|l| !l.starts_with("- answer("))
            .collect::<Vec<_>>()
            .join("\n");
        let tools = tools.as_str();
        let prompt = &request.prompt;
        // The `<user>` and `<now>` blocks are always there.
        let (user, now) = (
            block(prompt, "<user>", "</user>"),
            block(prompt, "<now>", "</now>"),
        );
        assert!(user.is_some() && now.is_some(), "{}", at(prompt));
        let (user, now) = (user.unwrap_or_default(), now.unwrap_or_default());
        let screen = block(prompt, "<screen>", "</screen>").unwrap_or_default();
        let context = block(prompt, "<context>", "</context>").unwrap_or_default();
        let sizes = [
            ("instructions", estimate(instructions), 450),
            ("tools", estimate(tools), 350),
            ("user", estimate(user), 250),
            ("screen", estimate(screen), 120),
            // About 40 (§3.1): the time and zone, quiet hours and the
            // next report, as they are.
            ("now", estimate(now), 50),
        ];
        eprintln!(
            "{persona}, \u{201c}{question}\u{201d}: {} context {} (prompt {}, request {})",
            sizes
                .iter()
                .map(|(name, tokens, _)| format!("{name} {tokens}"))
                .collect::<Vec<_>>()
                .join(", "),
            estimate(context),
            estimate(prompt),
            estimate(&request.instructions) + estimate(prompt),
        );
        for (name, tokens, most) in sizes {
            let shown = if name == "tools" { tools } else { "" };
            assert!(
                tokens <= most,
                "{}",
                at(&format!("{name} {tokens} > {most}\n{shown}"))
            );
        }
        // What the user told Bot, marked as theirs, and what Bot noticed.
        assert!(user.contains(TOLD_LEAD), "{}", at(user));
        assert!(user.contains(NOTICED_LEAD), "{}", at(user));
        // No count of 0 that wasn't asked about.
        let card = block(prompt, CARD_HEAD, "\n\n").unwrap_or_default();
        for part in card.lines().skip(1).flat_map(|l| l.split(" \u{b7} ")) {
            let mut words = part.split_whitespace();
            let (Some(_), Some(n)) = (words.next(), words.next()) else {
                continue;
            };
            assert_ne!(n, "0", "{}", at(card));
        }
        // No fact line joined by "; " (a record's quoted name aside).
        for line in prompt.lines() {
            assert!(!unquoted(line).contains("; "), "{}", at(line));
        }
    }
}
