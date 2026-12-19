//! 0.5.11 (the control run on Bot's memory rows 1, 2, 3 and 42: an Opus
//! control answered the on-device model's recorded requests offline and
//! found gaps no model can answer past), measured on the first step's
//! request for the long-running fixture, the one shaped like weeks of
//! use:
//! 1. every kind Bot's memory counts is named, or counted as more with
//!    where it all is, and the counts are the What Bot remembers screen's;
//! 2. every thing the user told Bot is said once, in one place (it was the
//!    newest three in `<user>` and all again in `<context>`), with what a
//!    report choice is set to beside its quote;
//! 3. no event is said twice (a Pattern's "22 times on 19 days" and the
//!    same acts again as "twice today");
//! 4. one voice: the user is "you" and Bot is "Bot" in `<user>`, `<now>`
//!    and every memory line, and "in their own words" is gone;
//! 5. watches are counted apart, as the screen and the guide say: not
//!    part of Bot's memory.
//!
//! The sizes are printed (`--no-capture`) for the evidence.

#![allow(
    clippy::unwrap_used,
    clippy::print_stderr,
    reason = "a test: a failed step fails the test; the sizes are its evidence"
)]

use crate::features::ai::engine::Embedding;
use crate::features::ai::run::estimate;
use crate::features::bot::about::LABELS;
use crate::features::bot::agent::sense::{ASIDE, USER, WORK};
use crate::features::bot::commands::bot_ask_with;
use crate::features::bot::dto::BotAskInput;
use crate::features::bot::fake::Fake;
use crate::features::bot::personas::Fixture;
use crate::features::bot::personas::bank::Screen;

/// The memory rows' questions, word for word (must-pass 1, 2, 3, 42).
const QUESTIONS: [&str; 4] = [
    "Whats in your memory?",
    "What do you remember about me?",
    "What have you learned about me?",
    "what do you know about me",
];

/// The text between `open` and `close` in `prompt` (tags left out).
fn block<'p>(prompt: &'p str, open: &str, close: &str) -> &'p str {
    let Some(start) = prompt.find(open).map(|at| at + open.len()) else {
        return "";
    };
    prompt[start..]
        .find(close)
        .map_or("", |end| &prompt[start..start + end])
}

/// A fake embedding where each of [`QUESTIONS`] means what the turns
/// about the user mean, so the user's own node seeds the walk at full
/// weight (Bot v3 §3.4) and the walk's memories meet Bot's memory topic.
fn about_the_user(text: &str) -> Embedding {
    let mut v = vec![0.0_f32; 16];
    let at = if USER.lines.contains(&text) || QUESTIONS.contains(&text) {
        0
    } else if ASIDE.lines.contains(&text) {
        1
    } else if WORK.lines.contains(&text) {
        2
    } else {
        3 + text.bytes().map(usize::from).sum::<usize>() % 13
    };
    if let Some(x) = v.get_mut(at) {
        *x = 1.0;
    }
    Embedding {
        sentence: v,
        words: None,
    }
}

/// The first request for `question` asked from `screen`, with the fake's
/// embeddings (`meaning`) or none.
fn first_request(
    fx: &Fixture,
    question: &str,
    screen: &Screen,
    meaning: bool,
) -> crate::features::ai::engine::Request {
    let fake = if meaning {
        Fake::new().with_embedder(Box::new(about_the_user))
    } else {
        Fake::new()
    };
    let input = BotAskInput {
        here: Some(crate::features::bot::personas::here_of(fx, screen)),
        ..BotAskInput::asking(question)
    };
    let _ = bot_ask_with(&fx.state, &input, &fake).unwrap();
    fake.requests.borrow()[0].clone()
}

/// The lines of Bot's memory topic in `context`.
fn memory_lines(context: &str) -> Vec<&str> {
    context
        .lines()
        .filter(|l| {
            LABELS
                .iter()
                .any(|label| l.starts_with(&format!("- {label} (memory): ")))
        })
        .collect()
}

/// How often `needle` stands in `hay`.
fn times(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

/// The memory lines under `LABELS[label]`.
fn under<'a>(memory: &[&'a str], label: usize) -> Vec<&'a str> {
    let lead = format!("- {} (memory): ", LABELS[label]);
    memory
        .iter()
        .filter(|l| l.starts_with(&lead))
        .copied()
        .collect()
}

/// The number before `words` in the count line ("3 facts" → 3).
fn counted(kept: &str, words: &str) -> usize {
    let parts: Vec<&str> = kept
        .split([',', ' ', '.'])
        .filter(|p| !p.is_empty())
        .collect();
    parts
        .windows(2)
        .find_map(|w| (w[1] == words).then(|| w[0].parse::<usize>().ok())?)
        .unwrap_or(0)
}

/// The "N more … are on What Bot remembers" line's N for a kind.
fn more(memory: &[&str], kind: &str) -> usize {
    memory
        .iter()
        .find_map(|l| {
            let said = l.split("(memory): ").nth(1)?;
            let (n, rest) = said.split_once(" more ")?;
            rest.starts_with(kind)
                .then(|| n.trim_start_matches("- ").parse().ok())?
        })
        .unwrap_or(0)
}

/// Every thing told on the long-running fixture: the truth sheet the
/// scorer reads (`longrun::truth`, from the fixture's own table) and the
/// report choices the fixture saved, as the store keeps them.
fn told_words(fx: &Fixture) -> Vec<String> {
    let truth = crate::features::bot::personas::longrun::truth(fx);
    let line = truth
        .lines()
        .find_map(|l| l.strip_prefix("- What the user told Bot: "))
        .unwrap();
    let mut words: Vec<String> = line
        .split("; ")
        .filter_map(|part| {
            let start = part.find('\u{201c}')? + '\u{201c}'.len_utf8();
            let end = part.find('\u{201d}')?;
            Some(part[start..end].to_owned())
        })
        .collect();
    assert_eq!(words.len(), 10, "the fixture's 10 told items: {line}");
    let storage = fx.state.storage.lock().unwrap();
    for record in crate::features::bot::user_card::told_records(&storage, 200) {
        if record
            .payload
            .get("slot")
            .and_then(serde_json::Value::as_str)
            == Some("report")
        {
            words.push(record.text.clone());
        }
    }
    assert_eq!(words.len(), 13, "and the 3 report choices: {words:?}");
    words
}

/// Gaps 1, 2, 4, 5 and 6 on the long-running fixture, each memory
/// question, with and without embeddings (with them the walk reaches the
/// user's own memories too, beside the memory topic).
#[test]
fn the_long_running_memory_requests_say_each_memory_once_in_one_voice() {
    let fx = crate::features::bot::personas::fixture("longrun").unwrap();
    let told = told_words(&fx);
    let summary = {
        let storage = fx.state.storage.lock().unwrap();
        crate::features::bot::memory_screen::summary(&storage).unwrap()
    };
    let sort = |code: &str| {
        summary
            .sorts
            .iter()
            .find(|s| s.sort == code)
            .map_or(0, |s| usize::try_from(s.count).unwrap())
    };
    assert_eq!(summary.told, 14, "the screen's told count: {summary:?}");
    for meaning in [false, true] {
        for question in QUESTIONS {
            // Each asked first, as the gate asks it: no earlier exchange.
            let fx = crate::features::bot::personas::fixture("longrun").unwrap();
            let request = first_request(&fx, question, &Screen::Bot, meaning);
            let at = format!("\u{201c}{question}\u{201d} (embeddings: {meaning})");
            let prompt = &request.prompt;
            let user = block(prompt, "<user>", "</user>");
            let context = block(prompt, "<context>", "</context>");
            let now = block(prompt, "<now>", "</now>");
            let memory = memory_lines(context);
            eprintln!(
                "{at}: user {}, context {} (memory {}), prompt {}, request {}",
                estimate(user),
                estimate(context),
                estimate(&memory.join("\n")),
                estimate(prompt),
                estimate(&request.instructions) + estimate(prompt)
            );
            assert!(!memory.is_empty(), "{at}: no memory topic\n{prompt}");
            // Gap 2: every thing told, once, in one place (the memory
            // topic); the name once, in `<user>`.
            let told_lines = under(&memory, 0);
            for words in &told {
                assert_eq!(
                    times(prompt, words),
                    1,
                    "{at}: \u{201c}{words}\u{201d} not said exactly once\n{prompt}"
                );
                assert!(
                    told_lines.iter().any(|l| l.contains(words.as_str())),
                    "{at}: {words} not under what was told\n{context}"
                );
            }
            assert_eq!(told_lines.len(), told.len(), "{at}: {context}");
            assert_eq!(times(prompt, "Jordan"), 1, "{at}: the name\n{prompt}");
            assert!(user.contains("your name is Jordan"), "{at}: {user}");
            // Gap 6: a report choice's quote stays whole, what it is set
            // to beside it, read from the setting.
            assert!(
                context.contains(
                    "\u{201c}Reports at 3 times weekdays\u{201d}, set to 8:30 AM, 12:30 PM and 5:30 PM on weekdays"
                ),
                "{at}: {context}"
            );
            // Gap 1: every kind counted is named or counted as more, the
            // counts the screen's own; no events (the screen lists none).
            let kept = memory
                .iter()
                .find(|l| l.contains("Bot keeps "))
                .copied()
                .unwrap_or_default();
            assert!(
                kept.contains("your name and 13 other things you told it"),
                "{at}: {kept}"
            );
            assert!(!kept.contains("event"), "{at}: {kept}");
            let noticed: Vec<&str> = under(&memory, 1)
                .into_iter()
                .filter(|l| l.contains("(memory): \u{201c}"))
                .collect();
            let patterns = under(&memory, 1)
                .into_iter()
                .filter(|l| l.contains(" times on "))
                .count()
                + under(&memory, 4).len();
            let facts = under(&memory, 5).len();
            assert_eq!(counted(kept, "things"), 3, "{at}: noticed, {kept}");
            // Named on an engine on this computer; elsewhere counted, with
            // where they are (ADR-0042 §7.5).
            let elsewhere = memory
                .iter()
                .find_map(|l| {
                    let said = l.split("(memory): Bot's ").nth(1)?;
                    said.contains("go only to an engine on this computer")
                        .then(|| said.split(' ').next()?.parse::<usize>().ok())?
                })
                .unwrap_or(0);
            assert_eq!(
                noticed.len() + more(&memory, "thing") + elsewhere,
                3,
                "{at}: {context}"
            );
            assert_eq!(
                counted(kept, "patterns") + counted(kept, "things"),
                sort("pattern"),
                "{at}: the screen's patterns, {kept}"
            );
            assert_eq!(
                patterns + more(&memory, "pattern"),
                counted(kept, "patterns"),
                "{at}: {context}"
            );
            assert_eq!(
                facts + more(&memory, "fact"),
                counted(kept, "facts"),
                "{at}: {context}"
            );
            assert!(
                counted(kept, "patterns") > 0 && counted(kept, "facts") > 0,
                "{at}: {kept}"
            );
            // Gap 4: one voice; no "in their own words" anywhere.
            for line in user
                .lines()
                .chain(now.lines())
                .chain(memory.iter().copied())
            {
                assert!(!line.to_lowercase().contains("the user"), "{at}: {line}");
            }
            for text in [prompt.as_str(), request.instructions.as_str()] {
                assert!(!text.contains("in their own words"), "{at}");
            }
            // Gap 5: watches aren't counted as memory.
            assert!(!kept.contains("watch"), "{at}: {kept}");
        }
    }
}

/// The start of each Pattern's sentence the screen lists, before its
/// count ("You acted on project “web”", "Account “Team” hit its usage
/// limit"), its first letter left out (a clause lowers it).
fn pattern_subjects(fx: &Fixture) -> Vec<String> {
    let storage = fx.state.storage.lock().unwrap();
    let now = crate::commands::now_millis();
    crate::features::bot::memory_screen::listed_for_bot(&storage, "pattern", 100, now)
        .into_iter()
        .filter(|l| l.item.noticed_key.is_none())
        .filter_map(|l| {
            let text = l.item.text;
            let cut = text.find(|c: char| c.is_ascii_digit())?;
            let head = text[..cut].trim_end();
            let head = head.strip_suffix(" once").unwrap_or(head).trim_end();
            Some(head.chars().skip(1).collect())
        })
        .collect()
}

/// Gap 3: no event said twice, on memory questions and on an everyday one
/// (where the `<user>` block names the strongest Patterns and the latest
/// events).
#[test]
fn no_event_is_said_twice() {
    let fx = crate::features::bot::personas::fixture("longrun").unwrap();
    let subjects = pattern_subjects(&fx);
    assert!(subjects.len() >= 4, "{subjects:?}");
    for (question, meaning) in [
        (QUESTIONS[0], false),
        (QUESTIONS[3], true),
        ("how are things", false),
    ] {
        let fx = crate::features::bot::personas::fixture("longrun").unwrap();
        let request = first_request(&fx, question, &Screen::Bot, meaning);
        let prompt = &request.prompt;
        let said = format!(
            "{}\n{}",
            block(prompt, "<user>", "</user>"),
            block(prompt, "<context>", "</context>")
        );
        for subject in &subjects {
            assert!(
                times(&said, subject) <= 1,
                "\u{201c}{question}\u{201d}: {subject} said twice\n{said}"
            );
        }
    }
}

/// Gap 5 on the personas with a watch: the memory count leaves it out and
/// says it apart, as the screen and the guide do.
#[test]
fn watches_are_counted_apart_from_memory() {
    for (persona, question) in [("maya", QUESTIONS[0]), ("rosa", QUESTIONS[1])] {
        let fx = crate::features::bot::personas::fixture(persona).unwrap();
        let request = first_request(&fx, question, &Screen::Bot, false);
        let context = block(&request.prompt, "<context>", "</context>");
        let memory = memory_lines(context);
        let kept = memory.iter().find(|l| l.contains("Bot keeps ")).unwrap();
        assert!(!kept.contains("watch"), "{persona}: {kept}");
        assert!(
            memory
                .iter()
                .any(|l| l.contains("You have 1 watch. Watches aren't part of Bot's memory")),
            "{persona}: {context}"
        );
    }
}
