//! Bot v3 §3.1 and §3.4 (slices 3 and 4), measured: the first step's
//! request on the 4K Apple row, for persona fixtures asked from Home. The
//! instructions (0.5.10's, the cap lifted by the maintainer's ruling) at
//! most 770 tokens and the tools 350; the `<user>` block
//! always there, about 250, with what the user told Bot (marked as theirs)
//! and what Bot noticed; `<screen>` about 120 and `<now>` about 50 (at most 60); the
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
            ("instructions", estimate(instructions), 770),
            ("tools", estimate(tools), 350),
            ("user", estimate(user), 250),
            ("screen", estimate(screen), 120),
            // About 40 (§3.1): the time and zone, quiet hours and the
            // next report, as they are.
            // 0.5.11: 60, its facts plain sentences, never "Label: value"
            // lines (the gate on 0.5.14: copied as they stood); the
            // instructions gave back as much.
            ("now", estimate(now), 60),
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
        let card =
            block(prompt, super::asked::COUNTS, super::asked::COUNTS_END).unwrap_or_default();
        for part in card.lines().flat_map(|l| l.split(" \u{b7} ")) {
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

/// The quoted spans of `text` (between \u{201c} and \u{201d}, or between
/// plain double quotes).
fn quotes(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (open, close) in [
        ('\u{201c}', '\u{201d}'),
        ('"', '"'),
        ('\u{201e}', '\u{201c}'),
    ] {
        let mut rest = text;
        while let Some(at) = rest.find(open) {
            let after = &rest[at + open.len_utf8()..];
            let Some(end) = after.find(close) else {
                break;
            };
            out.push(after[..end].to_owned());
            rest = &after[end + close.len_utf8()..];
        }
    }
    out
}

/// The gate on slices 2-4: an example's quoted reply ("I can't stop
/// sessions yet: …") was copied into 38 unrelated answers. No instruction
/// example, in any language, for a question or a sub-agent, on either
/// protocol, quotes what to reply: what follows its arrow quotes nothing
/// (what comes before it may quote the user's own words), and no quoted
/// span outside an example's asked words is a sentence.
#[test]
fn no_instruction_example_carries_a_quoted_reply() {
    use crate::features::bot::dto::BotLang;
    for lang in [BotLang::En, BotLang::De] {
        for sub in [false, true] {
            for native in [false, true] {
                let text = super::prompt::instructions(lang, sub, native);
                let mut in_examples = false;
                for line in text.lines() {
                    if line.ends_with(':') && !line.starts_with("- ") {
                        in_examples = line == "Examples:";
                        continue;
                    }
                    if in_examples && line.starts_with("- ") {
                        // The asked words come before the first arrow.
                        let replies = line.split('\u{2192}').skip(1).flat_map(quotes);
                        assert_eq!(replies.count(), 0, "a quoted reply in: {line}");
                        continue;
                    }
                    for quoted in quotes(line) {
                        let words = quoted.split_whitespace().count();
                        let sentence = quoted.trim_end().ends_with(['.', '!', '?', ':']);
                        assert!(!(sentence || words > 4), "a quoted sentence: {quoted}");
                    }
                }
            }
        }
    }
}
