//! Bot v3 §3.1 and §3.4 (slices 3 and 4), measured: the first step's
//! request on the 4K Apple row, for persona fixtures asked from Home. The
//! instructions (0.5.10's, the cap lifted by the maintainer's ruling) at
//! most 770 tokens and the tools 350; the `<user>` block
//! always there, about 250, with what the user told Bot (marked as theirs)
//! and what Bot noticed; `<screen>` about 120 and `<now>` about 50 (at most 70 at
//! its longest, at any time of day and in any zone); the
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
use crate::features::bot::fake::Fake;
use crate::features::bot::personas::bank::Screen;
use crate::features::bot::user_card::{ACTS_LEAD, IN_CONTEXT, NOTICED_LEAD, TOLD_LEAD};

/// The tools' heading, where the request's instructions part ends.
const TOOLS_HEAD: &str = "\n\nTools you may call this step:";

/// The adapter examples' heading, after the shared instructions.
const TUNING_HEAD: &str = "\n\nMore examples:";

/// The text between `open` and `close` in `prompt` (tags left out).
pub(super) fn block<'p>(prompt: &'p str, open: &str, close: &str) -> Option<&'p str> {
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
    fake.first_request_on(&fx, &Screen::Home, question)
}

/// The most the `<now>` block holds at its longest ([`longest_now`]):
/// 68 measured (10 PM on a September Wednesday, inside quiet hours, the
/// next report on another day, the longest zone name), and 2 for a
/// fixture's other words.
const NOW_MOST: u32 = 70;

/// The longest real time zone name (IANA's), so the `<now>` cap holds on
/// any Mac whatever its zone.
const LONGEST_ZONE: &str = "America/Argentina/ComodRivadavia";

/// `persona`'s `<now>` block (tags left out) at its longest: every half
/// hour of a September week (the longest month's name, every weekday,
/// two-digit days and hours, in and out of quiet hours), from the lines
/// the agent gives ([`Environment::now_lines`], `now_facts`,
/// [`now_piece`]), its zone named as the longest one. The real request's
/// clock moves with the time of day; this one doesn't.
///
/// [`Environment::now_lines`]: crate::features::bot::environment::Environment::now_lines
/// [`now_piece`]: super::given::now_piece
fn longest_now(persona: &str) -> String {
    use crate::features::bot::environment::{Environment, MachineStatus, clock_env};
    // Thursday 24 September 2026, 00:00 UTC.
    const START_MS: i64 = 1_790_208_000_000;
    const HALF_HOUR_MS: i64 = 30 * 60 * 1000;
    let fx = crate::features::bot::personas::fixture(persona).unwrap();
    let mut longest = String::new();
    for step in 0..7 * 48 {
        let at = START_MS + step * HALF_HOUR_MS;
        let env = Environment {
            clock: clock_env(at),
            machine: MachineStatus::default(),
        };
        let now = env
            .now_lines(crate::features::bot::dto::BotLang::En)
            .lines()
            .map(|line| {
                match line
                    .strip_prefix("Time zone: ")
                    .and_then(|zone| zone.split_once(','))
                {
                    Some((_, offset)) => format!("Time zone: {LONGEST_ZONE},{offset}"),
                    None => line.to_owned(),
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let facts = crate::features::bot::about_reports::now_facts(&fx.state, at);
        let piece = super::given::now_piece(&now, &facts);
        let lines = piece.items.split_last().map_or(&[][..], |(_, lines)| lines);
        let block = format!("\n{}\n", lines.join("\n"));
        if estimate(&block) > estimate(&longest) {
            longest = block;
        }
    }
    longest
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
        // 0.5.11 (`docs/design/bot-model-adapters.md`): the answering
        // model's adapter examples follow the shared instructions, in a
        // share of their own; the fake answers as Apple's model.
        let (instructions, tuning) = instructions
            .split_once(TUNING_HEAD)
            .unwrap_or((instructions, ""));
        assert!(!tuning.is_empty(), "{}", request.instructions);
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
        let longest = longest_now(persona);
        let sizes = [
            ("instructions", estimate(instructions), 770),
            ("tuning", estimate(tuning), 220),
            ("tools", estimate(tools), 350),
            ("user", estimate(user), 250),
            ("screen", estimate(screen), 120),
            // About 40 (§3.1): the time and zone, quiet hours and the
            // next report, as they are.
            // 0.5.11: 60, its facts plain sentences, never "Label: value"
            // lines (the gate on 0.5.14: copied as they stood); the
            // instructions gave back as much. 0.5.11, later: measured at
            // its longest ([`longest_now`], [`NOW_MOST`]), never at the
            // clock the test runs at (the real one read 62-63 late in the
            // evening, inside quiet hours, and failed the 60).
            ("now", estimate(&longest), NOW_MOST),
        ];
        eprintln!(
            "{persona}, \u{201c}{question}\u{201d}: {} context {} (now at this clock {}; prompt {}, request {})",
            sizes
                .iter()
                .map(|(name, tokens, _)| format!("{name} {tokens}"))
                .collect::<Vec<_>>()
                .join(", "),
            estimate(context),
            estimate(now),
            estimate(prompt),
            estimate(&request.instructions) + estimate(prompt),
        );
        for (name, tokens, most) in sizes {
            let shown = match name {
                "tools" => tools,
                "now" => longest.as_str(),
                _ => "",
            };
            assert!(
                tokens <= most,
                "{}",
                at(&format!("{name} {tokens} > {most}\n{shown}"))
            );
        }
        // What the user told Bot, marked as theirs, and what Bot noticed
        // (the user's own acts said to "you", under a lead naming them
        // theirs). 0.5.11: with Bot's memory topic in the context, said
        // there only, the card pointing at it.
        if user.contains(IN_CONTEXT.trim_start_matches("- ")) {
            assert!(!user.contains(TOLD_LEAD), "{}", at(user));
            assert!(
                context.contains("You told Bot (memory): "),
                "{}",
                at(context)
            );
            assert!(
                context.lines().any(|l| {
                    (l.starts_with("- Bot noticed (memory): ")
                        && !l.contains("Learning from what you do"))
                        || l.starts_with("- Your own acts, as Bot noticed them (memory): ")
                }),
                "{}",
                at(context)
            );
        } else {
            assert!(user.contains(TOLD_LEAD), "{}", at(user));
            assert!(
                user.contains(NOTICED_LEAD) || user.contains(ACTS_LEAD),
                "{}",
                at(user)
            );
        }
        user_acts_read_as_theirs(user);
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

/// The user's own acts are said to "you" under [`ACTS_LEAD`], never as
/// "the user", "they" or "I" acting (the control run: "The user acted on
/// …" came back as "they acted on …"; the gate on slices 2-4: a bare
/// "acted on …" came back as "I acted on …").
fn user_acts_read_as_theirs(user: &str) {
    for line in user.lines() {
        let lower = line.to_lowercase();
        for wrong in ["the user acted", "they acted", "i acted", "bot acted"] {
            assert!(!lower.contains(wrong), "{wrong}: {line}");
        }
        if let Some(act) = line.strip_prefix(ACTS_LEAD) {
            assert!(act.starts_with("You "), "{line}");
        }
    }
}

/// What a user tells Bot over weeks: 14 things, as the long-running
/// fixture's memory count said (generated, never anyone's words).
const TOLD: [&str; 14] = [
    "I prefer short answers",
    "the api deploys on Thursdays",
    "the Team account is for client work only",
    "docs is low priority this month",
    "I review pull requests in the morning",
    "infra changes need a second look",
    "my dog is called Biscuit",
    "I'm away next Friday",
    "I work from Lisbon",
    "the release train leaves on Mondays",
    "I like the dark theme",
    "the mobile app ships in March",
    "my standup is at ten",
    "I keep my notes in the docs repo",
];

/// Bot v3 (the control run, rows 1–3 and 42 on the long-running fixture:
/// the memory count said 14 things told, 7 reached the request): asked
/// about themselves or Bot's memory, every thing the user told Bot
/// reaches the first request on the 4K row, each marked as told, all of
/// them before anything Bot noticed; what Bot noticed says how sure Bot
/// is, with what the user tells always winning; and where each is seen,
/// corrected or forgotten, as the app names it.
#[test]
fn every_told_item_reaches_a_question_about_the_user() {
    use crate::features::bot::about::{LABELS, WHERE_LINE};
    for question in ["What do you remember about me?", "Whats in your memory?"] {
        let fx = crate::features::bot::personas::fixture("maintainer").unwrap();
        let world = crate::features::bot::world::gather(&fx.state).unwrap();
        for words in TOLD {
            crate::features::bot::memory::remember(&fx.state, &world, words, "t-told")
                .unwrap()
                .unwrap();
        }
        let prompt = Fake::new()
            .first_request_on(&fx, &Screen::Home, question)
            .prompt;
        let context = block(&prompt, "<context>", "</context>").unwrap_or_default();
        eprintln!(
            "\u{201c}{question}\u{201d}: context {} (prompt {})",
            estimate(context),
            estimate(&prompt)
        );
        let told = format!("{} (memory): ", LABELS[0]);
        for words in TOLD {
            assert!(
                context
                    .lines()
                    .any(|l| l.contains(&told) && l.contains(words)),
                "{question}: {words} not told in\n{context}"
            );
        }
        // Every told item before anything noticed.
        let last_told = context.rfind(&told).unwrap();
        for label in [LABELS[1], LABELS[4]] {
            if let Some(noticed) = context.find(&format!("{label} (memory): ")) {
                assert!(last_told < noticed, "{question}: {context}");
            }
        }
        // A told item is never said as noticed or learned: elsewhere
        // (the world model's lines) it is marked as the user's own.
        for line in context.lines().filter(|l| !l.contains(&told)) {
            if TOLD.iter().any(|words| line.contains(words)) {
                let lower = line.to_lowercase();
                assert!(
                    lower.contains("you said")
                        && !lower.contains("noticed")
                        && !lower.contains("learned"),
                    "{question}: {line}"
                );
            }
        }
        if context.contains(&format!("{} (memory): ", LABELS[1])) {
            assert!(
                context.contains("What you tell Bot always wins over what Bot noticed."),
                "{question}: {context}"
            );
        }
        let where_said = WHERE_LINE.trim_start_matches("- ");
        assert!(context.contains(where_said), "{question}: {context}");
    }
}

/// The quoted spans of `text` (between \u{201c} and \u{201d}, or between
/// plain double quotes).
fn quotes(text: &str) -> Vec<String> {
    crate::features::ai::world::reflect::spans_between(
        text,
        &[
            ('\u{201c}', '\u{201d}'),
            ('"', '"'),
            ('\u{201e}', '\u{201c}'),
        ],
    )
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// The gate on slices 2-4: an example's quoted reply ("I can't stop
/// sessions yet: …") was copied into 38 unrelated answers. No instruction
/// example, in any language, for a question or a sub-agent, on either
/// protocol, quotes what to reply: what follows its arrow quotes nothing
/// (what comes before it may quote the user's own words), and no quoted
/// span outside an example's asked words is a sentence.
#[test]
fn no_instruction_example_carries_a_quoted_reply() {
    for text in super::prompt::every_instructions() {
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

/// 0.5.11 (`docs/design/bot-model-adapters.md`): Apple's model gets its
/// adapter's examples after the shared instructions; a model with no
/// adapter gets the shared request unchanged, its tuning room left to
/// the smart context.
#[test]
fn only_a_model_with_an_adapter_gets_its_examples() {
    let fx = crate::features::bot::personas::fixture("maya").unwrap();
    let asked = |model: &Fake| {
        let input = crate::features::bot::dto::BotAskInput {
            question: "what needs me".to_owned(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here: None,
            setup: None,
        };
        let _ = crate::features::bot::commands::bot_ask_with(&fx.state, &input, model);
        model.requests.borrow()[0].instructions.clone()
    };
    let apple = asked(&Fake::new());
    assert!(apple.contains(TUNING_HEAD), "{apple}");
    let adapter =
        crate::features::ai::engines::adapters::for_model(Some("apple-on-device")).unwrap();
    for example in adapter.examples {
        assert!(apple.contains(example), "{example}");
    }
    let other = asked(&Fake::new().answering_as("qwen3-1-7b-q8"));
    assert!(!other.contains(TUNING_HEAD), "{other}");
    assert_eq!(
        other.split_once(TOOLS_HEAD).map(|(a, _)| a),
        apple.split_once(TUNING_HEAD).map(|(a, _)| a),
    );
}

/// 0.5.11 (the 0.5.70 gate's dropped facts: "thx" and "tell me a joke"
/// read the whole `<user>` block back): a turn whose meaning is aside
/// keeps `<user>` to who the user is, none of their Accounts or work; a
/// work turn keeps it whole. Turns written for it, none from the bank.
#[test]
fn small_talk_keeps_the_user_block_to_who_they_are() {
    const ASIDE: &str = "cheers, that was handy";
    const WORK: &str = "anything I should look at";
    let fx = crate::features::bot::personas::fixture("maya").unwrap();
    let user_of = |question: &str| {
        let model = Fake::new().with_embedder(Box::new(|text: &str| {
            crate::features::bot::fake_embeddings::aside_or_work(text, &[ASIDE], &[WORK])
        }));
        let input = crate::features::bot::dto::BotAskInput {
            question: question.to_owned(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here: None,
            setup: None,
        };
        let _ = crate::features::bot::commands::bot_ask_with(&fx.state, &input, &model);
        let prompt = model.requests.borrow()[0].prompt.clone();
        block(&prompt, "<user>", "</user>")
            .unwrap_or_default()
            .to_owned()
    };
    let aside = user_of(ASIDE);
    assert!(!aside.contains("- You have "), "{aside}");
    let work = user_of(WORK);
    assert!(work.contains("- You have "), "{work}");
}
