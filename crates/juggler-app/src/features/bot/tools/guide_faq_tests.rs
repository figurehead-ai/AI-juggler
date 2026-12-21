//! The guide's FAQ (AJ-E3872 req. 1): built from every `asks:` line,
//! each entry at its section, found by phrase, meaning and words.

#![allow(clippy::unwrap_used, reason = "a test: a failed step fails it")]

use super::{By, FAQ_LEAD, entries, found, line};
use crate::features::bot::meaning::Meaning;

fn entry_of(question: &str) -> usize {
    entries()
        .iter()
        .position(|e| e.question == question)
        .ok_or_else(|| format!("no entry {question:?}"))
        .unwrap()
}

/// One entry per question of every `asks:` line, none lost; a page's own
/// questions point at its opening, a section's at that section.
#[test]
fn every_asks_question_is_an_entry_at_its_section() {
    let asked: usize = super::PAGES
        .iter()
        .map(|(_, body)| {
            body.lines()
                .filter_map(|l| l.trim().strip_prefix("<!-- asks:"))
                .map(|rest| {
                    rest.split('|')
                        .filter(|q| !q.trim().trim_end_matches("-->").trim().is_empty())
                        .count()
                })
                .sum::<usize>()
        })
        .sum();
    assert_eq!(entries().len(), asked);
    let at = |q: &str| entries()[entry_of(q)].clone();
    let add = at("How do I add an account?");
    assert_eq!((add.page, add.heading.as_str()), ("accounts", "Add an app"));
    let pool = at("What is a pool?");
    assert_eq!((pool.page, pool.heading.as_str()), ("pools", "Pools"));
    let cap = at("What happens when I hit my usage cap?");
    assert_eq!(cap.page, "usage-and-limits");
    assert_ne!(
        cap.heading, "Usage and limits",
        "a section's questions are its own"
    );
    let next = at("When is the next report?");
    assert_eq!(
        (next.page, next.heading.as_str()),
        ("home-feed", "Bot reports")
    );
    for e in entries() {
        assert_eq!(super::super::chunks()[e.chunk].page, e.page, "{e:?}");
        assert!(!e.question.contains("-->"), "{e:?}");
    }
}

/// The three searches, each with its own bar; small talk and questions
/// about the user's own records find none.
#[test]
fn an_entry_is_found_by_phrase_meaning_or_words() {
    assert_eq!(
        found("what is a pool", None),
        Some((entry_of("What is a pool?"), By::Phrase))
    );
    assert_eq!(
        found("Sorry, how do I add an account?", None),
        Some((entry_of("How do I add an account?"), By::Phrase))
    );
    let (at, by) = found("keep alive for my claude app, what is that", None).unwrap();
    assert_eq!(by, By::Words);
    assert_eq!(entries()[at].heading, "Keep apps alive");
    // 0.5.11 (the gate, must 46: "can work move to my other account
    // automatically?" found no entry by its words, beside the provider
    // page's "Why didn't it switch my work automatically?"): the switching
    // page says it on an engine without embeddings.
    let (at, _) = found("can work move to my other account automatically?", None).unwrap();
    assert_eq!(entries()[at].page, "switching");
    // 0.5.11 (the gate, must 89: "what's in a report" said the guide's
    // example window as the user's): the section's opening answers it.
    let (at, by) = found("what's in a report", None).unwrap();
    assert_eq!(
        (entries()[at].page, entries()[at].heading.as_str(), by),
        ("home-feed", "Bot reports", By::Phrase)
    );
    let meaning = Meaning::of_margins(&[])
        .with_faq(entry_of("How do switches work?"), 0.31)
        .with_faq(entry_of("What is a pool?"), 0.12);
    assert_eq!(
        found(
            "tell me about moving chats between subscriptions",
            Some(&meaning)
        ),
        Some((entry_of("How do switches work?"), By::Meaning))
    );
    // Two entries of other sections as near: not sure, so none by meaning.
    let close = Meaning::of_margins(&[])
        .with_faq(entry_of("How do switches work?"), 0.31)
        .with_faq(entry_of("What is a pool?"), 0.29);
    assert_eq!(found("blorp", Some(&close)), None);
    for none in [
        "which session started first",
        "thx",
        "tell me a joke",
        "what is 3+5",
        "Recommend a good book.",
        "how many accounts do I have",
    ] {
        assert_eq!(found(none, None), None, "{none}");
    }
}

/// The line says the question, where the guide answers it and, when no
/// passage holds that section, its opening.
#[test]
fn the_line_points_at_its_section() {
    let said = line("what is a pool", None).unwrap();
    assert!(said.starts_with(FAQ_LEAD), "{said}");
    assert!(
        said.contains("\u{201c}What is a pool?\u{201d} is answered in \u{201c}Pools\u{201d}"),
        "{said}"
    );
    assert!(
        said.contains("A pool is a team of your AI sessions"),
        "{said}"
    );
    assert!(line("thx", None).is_none());
}

/// The lookup stays inside the context builder's budget (W5's: a whole
/// smart context in under 14 ms on the large world): an FAQ line, the
/// passage's choice included, well under it, the index built once.
/// 0.5.11 (CI's loaded runner measured 5.9 ms by the wall clock, a Mac
/// 1.5 ms, on a path this release didn't change): this thread's CPU time,
/// as the world's budget tests measure, after a warm-up, the median of
/// seven rounds; the 5 ms limit stays.
#[test]
fn a_lookup_stays_inside_the_context_budget() {
    let asked = [
        "what is a pool",
        "how do switches work",
        "what does Keep alive do",
        "when's the next report",
        "which session started first",
        "can work move to my other account automatically?",
    ];
    for question in asked {
        let _ = line(question, None);
    }
    let mut rounds: Vec<std::time::Duration> = (0..7)
        .map(|_| {
            let started = cpu_time::ThreadTime::now();
            for question in asked {
                let _ = line(question, None);
            }
            started.elapsed() / u32::try_from(asked.len()).unwrap()
        })
        .collect();
    rounds.sort();
    let each = rounds[rounds.len() / 2];
    eprintln!("an FAQ line takes {each:?} of CPU time (median of {rounds:?})");
    assert!(each < std::time::Duration::from_millis(5), "{each:?}");
}

/// 0.5.11 (the gate's 0.5.70 run, must 72: the section's list, where "at
/// most 3 times in 10 minutes" is, was a chunk of its own and never came):
/// a question the FAQ answers whole reads its section on past its first
/// chunk, by either of the section's own questions; the passage stays in
/// its room.
#[test]
fn an_faq_question_reads_its_whole_section() {
    for asked in [
        "what does Keep alive do",
        "Will an app I keep alive start again if it quits?",
    ] {
        let said = super::super::passage(asked, None).unwrap();
        assert!(
            said.contains("At most 3 times in 10 minutes"),
            "{asked}: {said}"
        );
        assert!(said.contains("off by default"), "{asked}: {said}");
        assert!(
            said.chars().count() < super::super::PASSAGE_CHARS * 3 + 200,
            "{said}"
        );
    }
}
