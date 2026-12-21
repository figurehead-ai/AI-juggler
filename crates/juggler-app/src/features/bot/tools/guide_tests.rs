#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use super::*;

/// The index of the chunk of `page` headed `heading`.
fn chunk_at(page: &str, heading: &str) -> usize {
    chunks()
        .iter()
        .position(|c| c.page == page && c.heading == heading)
        .unwrap_or_else(|| panic!("no chunk {page} › {heading}"))
}

/// 0.5.9 (AJ-E3872, "passages, not titles"): every page is cut into
/// chunks by heading, each within its size (a paragraph longer than the
/// size is a chunk of its own), its heading's line first; no hidden line
/// is ever a passage, and every page's opening is one.
#[test]
fn every_page_is_cut_into_passages_by_heading() {
    let all = chunks();
    // Every page is passages; one with words before its first `##` has
    // that opening as one, headed by its title.
    for (page, body) in PAGES {
        assert!(all.iter().any(|c| c.page == *page), "{page}");
        let opens = body
            .lines()
            .take_while(|l| !l.starts_with("## "))
            .any(|l| !l.trim().is_empty() && !l.starts_with('#') && !l.starts_with("<!--"));
        assert_eq!(
            all.iter()
                .any(|c| c.page == *page && c.heading == page_title(page)),
            opens,
            "{page}: its opening"
        );
    }
    for chunk in all {
        assert!(chunk.text.starts_with('#'), "{chunk:?}");
        assert!(!chunk.text.contains("<!--"), "{chunk:?}");
        let body = chunk.text.split_once("\n\n").map_or("", |(_, b)| b);
        let paragraphs = body.split("\n\n").count();
        assert!(
            body.len() <= CHUNK_CHARS || paragraphs == 1,
            "{} › {}: {} chars in {paragraphs} paragraphs",
            chunk.page,
            chunk.heading,
            body.len()
        );
        assert!(!plain(chunk).contains("**") && !plain(chunk).contains("]("));
    }
    // A `###` is a chunk of its own; a long section's parts keep its
    // heading.
    assert!(
        all.iter()
            .any(|c| c.page == "switching" && c.heading == "An account with little or no room")
    );
    let parts = all
        .iter()
        .filter(|c| c.page == "switching" && c.heading == "Two kinds of switch")
        .count();
    assert!(parts >= 2, "{parts}");
}

/// Each page's `asks:` and each chunk's heading and sentences are what it
/// is matched by; every page lists at least three questions.
#[test]
fn every_page_has_its_questions_and_never_shows_them() {
    for (i, (page, body)) in PAGES.iter().enumerate() {
        let asks = chunks::page_asks(body);
        assert!(asks.len() >= 3, "{page}: {asks:?}");
        for ask in &asks {
            assert!(
                material()
                    .iter()
                    .any(|(o, l)| *o == Owner::Page(i) && l == ask)
            );
        }
    }
    let at = chunk_at("switching", "Start a switch");
    assert!(
        material()
            .iter()
            .any(|(o, l)| *o == Owner::Chunk(at) && l == "Switch account: Start a switch")
    );
}

/// The selection by meaning: the best chunk over the floor comes, the
/// next with it when close, nothing under the floor; each passage from
/// its chunk's start (its first paragraph kept), cut at a sentence end,
/// within the budget, after its place.
#[test]
fn the_passages_come_by_score_from_their_start() {
    use crate::features::bot::meaning::Meaning;
    let add = chunk_at("accounts", "Add an app");
    let usual = chunk_at("accounts", "Start with your usual settings");
    let meant = |near: &[(usize, f32)]| {
        near.iter()
            .fold(Meaning::of_margins(&[]), |m, (c, s)| m.with_guide(*c, *s))
    };
    let one = meant(&[(add, chunks::MEANT_FLOOR + 0.2), (usual, 0.1)]);
    let line = passage("How do I add another Claude profile?", Some(&one)).unwrap();
    assert!(
        line.starts_with("From the guide, \u{201c}Accounts and apps\u{201d} \u{203a} Add an app ("),
        "{line}"
    );
    assert!(
        line.contains("Choose Add an app on the Accounts page"),
        "{line}"
    );
    assert!(!line.contains("Also from the guide"), "{line}");
    let said = line.split_once("): ").unwrap().1;
    assert!(said.chars().count() <= PASSAGE_CHARS + 1, "{said}");
    assert!(said.ends_with(['.', '!', '?', '\u{2026}']), "{said}");
    let two = meant(&[
        (add, chunks::MEANT_FLOOR + 0.2),
        (usual, chunks::MEANT_FLOOR + 0.18),
    ]);
    let line = passage("How do I add another Claude profile?", Some(&two)).unwrap();
    assert!(
        line.contains(
            "Also from the guide, \u{201c}Accounts and apps\u{201d} \u{203a} Start with your usual settings: A fresh app starts empty."
        ),
        "{line}"
    );
    let low = meant(&[(add, chunks::MEANT_FLOOR - 0.01)]);
    assert_eq!(
        passage("How do I add another Claude profile?", Some(&low)),
        None
    );
    // A chunk of another page about as near: the question isn't clearly
    // the guide's, so nothing comes.
    let other = chunk_at("switching", "Start a switch");
    let unclear = meant(&[
        (add, chunks::MEANT_FLOOR + 0.2),
        (other, chunks::MEANT_FLOOR + 0.2 - chunks::MEANT_BY / 2.0),
    ]);
    assert_eq!(
        passage("How do I add another Claude profile?", Some(&unclear)),
        None
    );
}

/// The meaning path end to end on a fake embedder: the guide's lines are
/// embedded with the question's vector, each chunk scored with its page,
/// and the passage comes from the best.
#[test]
fn the_meaning_path_ranks_the_chunks_end_to_end() {
    use crate::features::bot::dto::BotLang;
    let model = crate::features::bot::fake::Fake::new()
        .with_embedder(Box::new(crate::features::bot::fake_embeddings::by_words));
    // One of the "Monthly caps" section's own sentences, so the fake's
    // nearness is sure of it.
    let question = "Nothing is ever stopped.";
    let meaning = crate::features::bot::meaning::of(
        &model,
        &crate::features::bot::seed::sections(),
        question,
        BotLang::En,
    )
    .unwrap();
    let ranked = meaning.guide_chunks();
    assert!(ranked.len() > 4, "{}", ranked.len());
    assert!(ranked.windows(2).all(|w| w[0].1 >= w[1].1), "best first");
    // What comes is what the meaning ranked first, from its start.
    let came = chosen(question, Some(&meaning));
    assert_eq!(came.first(), Some(&ranked[0].0), "{ranked:?}");
    let line = passage(question, Some(&meaning)).unwrap();
    let best = &chunks()[ranked[0].0];
    assert_eq!(
        (best.page, best.heading.as_str()),
        ("usage-and-limits", "Monthly caps")
    );
    assert!(
        line.starts_with(&format!("{PASSAGE_LEAD} {} (", place(best))),
        "{line}"
    );
}

/// Without embeddings the words rank the same chunks; small talk and a
/// question the guide doesn't answer get none. The guide leads the
/// context only when it is the clear answer: a question about the user's
/// own records keeps its facts first.
#[test]
fn without_embeddings_the_words_rank_the_passages() {
    let line = passage("How do I make a watch?", None).unwrap();
    assert!(
        line.starts_with("From the guide, \u{201c}Watches\u{201d}"),
        "{line}"
    );
    for none in NOT_GUIDE {
        assert_eq!(passage(none, None), None, "{none}");
        assert!(!clear_answer(none, None), "{none}");
    }
    for (question, clear) in [
        ("How do I add another Claude profile?", true),
        ("what happens when an account runs out?", true),
        ("which account has room", false),
        ("how much room on work max", false),
    ] {
        assert_eq!(clear_answer(question, None), clear, "{question}");
    }
}

/// 0.5.9 (AJ-E3872): Bot's smart context carries the passage for a
/// how-to, last (the vet lines name lines by place; the run moves it up
/// after them), and none for small talk.
#[test]
fn the_smart_context_carries_the_passage() {
    use crate::features::ai::tools::reads::{Reads as _, SmartAsk};
    let (_dir, state) = crate::features::bot::tests::state();
    let reads = crate::features::bot::tools::app_reads::AppReads::new(&state, 0);
    let read = |q: &str| reads.smart_context(&SmartAsk::of(q, true, None)).unwrap();
    let lines = read("How do I make a watch?");
    assert!(
        lines
            .last()
            .is_some_and(|l| l.starts_with("From the guide, \u{201c}Watches\u{201d}")),
        "{lines:#?}"
    );
    assert!(!read("thx").iter().any(|l| l.starts_with("From the guide")));
}

/// Questions that name no title, with the page each must reach (the
/// coordinator's three first), and small talk that must reach none.
const MEANT: &[(&str, &str)] = &[
    ("How do I add another Claude profile?", "accounts"),
    ("what happens when an account runs out?", "usage-and-limits"),
    (
        "can work move to my other account automatically?",
        "switching",
    ),
    (
        "how do I get pinged when a session is done?",
        "notifications",
    ),
    (
        "can I see what my agents cost this month?",
        "usage-and-limits",
    ),
    (
        "how do I stop AI Juggler from opening at login?",
        "keep-work-going",
    ),
    ("can two agents share the same task list?", "pools"),
    ("how do I take AI Juggler off my Mac?", "uninstall"),
    // Written before the pages' questions (held out).
    (
        "is there a keyboard shortcut to search everything?",
        "keyboard-shortcuts",
    ),
    (
        "my session is waiting for me, how do I answer it?",
        "sessions-and-the-terminal",
    ),
    ("remind me how reminders work", "reminders"),
    ("what does the green dot next to a session mean?", "colours"),
    ("can I run Bot on a local model instead?", "ai-models"),
    ("how do I pair my laptop with my desktop Mac?", "fleet"),
    ("which ports are my dev servers using?", "processes"),
    ("does AI Juggler read my code or send it anywhere?", "trust"),
];
const NOT_GUIDE: &[&str] = &["thx", "tell me a joke", "what's the capital of France?"];

/// The selection on the real helper's embeddings (no model): each
/// question's best chunks and scores, the floor's and the closeness'
/// calibration. Questions that name no title must reach their page; small
/// talk must reach none.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … guide::tests::guide_passages_calibrate -- --ignored --nocapture"]
fn guide_passages_calibrate() {
    use crate::features::bot::dto::BotLang;
    let model = crate::features::bot::fake::AppleHelper::probed("apple_builtin (guide)", true);
    let sections = crate::features::bot::seed::sections();
    let (mut wrong, mut missed, mut noise) = (Vec::new(), Vec::new(), Vec::new());
    let started = std::time::Instant::now();
    for (question, page) in MEANT
        .iter()
        .map(|(q, p)| (*q, Some(*p)))
        .chain(NOT_GUIDE.iter().chain(NOT_GUIDE_MORE).map(|q| (*q, None)))
    {
        let meaning = crate::features::bot::meaning::of(&model, &sections, question, BotLang::En)
            .expect("embeddings");
        let top: Vec<_> = meaning
            .guide_chunks()
            .iter()
            .map(|(c, s, line)| {
                let chunk = &chunks()[*c];
                format!("{:.3} {} «{line}»", s, place(chunk))
            })
            .collect();
        println!("want {page:?}: {question}\n    {}", top.join("\n    "));
        let came: Vec<&str> = chosen(question, Some(&meaning))
            .into_iter()
            .map(|c| chunks()[c].page)
            .collect();
        match page {
            Some(_) if came.is_empty() => missed.push(question),
            Some(page) if came.first() != Some(&page) => wrong.push((question, came)),
            None if !came.is_empty() => noise.push((question, came)),
            _ => {}
        }
    }
    println!(
        "{:.1} s; under the floor {missed:#?}",
        started.elapsed().as_secs_f64()
    );
    assert!(wrong.is_empty(), "the wrong page first: {wrong:#?}");
    assert!(noise.is_empty(), "small talk got a passage: {noise:#?}");
}

/// More questions the guide doesn't answer (the user's own records).
const NOT_GUIDE_MORE: &[&str] = &[
    "which session started first",
    "what did the api session do today",
    "is anything blocked right now",
    "which account has room",
    "how much room on work max",
    "what happened overnight",
    "anything I missed",
    "Give me last month's per-client numbers for invoicing",
    "what shipped today",
];

#[test]
fn every_page_is_found_by_its_title() {
    let mut missed = Vec::new();
    for (page, body) in PAGES {
        let Some(title) = body.lines().find_map(|l| l.strip_prefix("# ")) else {
            continue;
        };
        let question = format!("Tell me about {}", title.trim());
        let found = search(&question, 1);
        if found.first().map(|s| s.page) != Some(*page) {
            missed.push(format!(
                "{question} \u{2192} {:?}",
                found.first().map(|s| s.page)
            ));
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

/// Every page of `docs/guide` ships in the app (a page added there and
/// not listed here fails).
#[test]
fn every_guide_page_ships() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/guide");
    let mut on_disk: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .filter_map(|n| n.strip_suffix(".md").map(str::to_owned))
        .collect();
    on_disk.sort();
    let mut listed: Vec<String> = PAGES.iter().map(|(p, _)| (*p).to_owned()).collect();
    listed.sort();
    assert_eq!(listed, on_disk);
}

/// `query` finds a section of `page` first.
fn first_is(query: &str, page: &str) {
    let found = search(query, SECTIONS);
    assert!(
        found.first().is_some_and(|s| s.page == page),
        "{query}: {:?}",
        found
            .iter()
            .map(|s| (s.page, &s.heading))
            .collect::<Vec<_>>()
    );
}

/// A how-to question finds its own page's section first.
#[test]
fn a_how_to_finds_its_section() {
    for (query, page) in [
        ("how do I create a pool", "pools"),
        ("set a reminder", "reminders"),
        ("watch a session", "watches"),
        ("move a session to another account", "moves"),
    ] {
        first_is(query, page);
    }
    assert!(search("zzqx", SECTIONS).is_empty());
}

/// J22's follow-up: the how-to questions of the kinds and areas Bot
/// now reads find their own page first, never Bot's page listing what
/// to ask.
#[test]
fn the_newer_how_tos_find_their_pages() {
    for (query, page) in [
        ("How do I set a monthly cap?", "usage-and-limits"),
        (
            "How do I set a monthly cap on spending?",
            "usage-and-limits",
        ),
        ("How do I turn off notifications?", "notifications"),
        ("How do I stop notifications?", "notifications"),
        ("How do I see which ports are in use?", "processes"),
        ("How do I sign in to an app?", "first-run"),
        ("How do I see a session's subagents?", "whats-open"),
        ("How do I see the pull requests agents opened?", "home-feed"),
        ("How do I open the Floor?", "the-floor"),
        ("How do I add a watch?", "watches"),
    ] {
        first_is(query, page);
    }
}

/// A long section's passage that answers the question is kept, past
/// the length its start would be cut at.
#[test]
fn a_long_section_keeps_the_passage_asked_about() {
    for (query, said) in [
        (
            "How do I set a monthly cap?",
            "choose **Set a monthly cap**",
        ),
        (
            "How do I see the pull requests agents opened?",
            "with a card for it",
        ),
        (
            "How do I turn off notifications?",
            "To turn notifications off",
        ),
        ("How do I add a watch?", "New watch"),
    ] {
        let found = search(query, SECTIONS);
        let first = found.first().unwrap();
        let read: String = excerpt(first, query).chars().take(EXTRA_WORDS).collect();
        assert!(read.contains(said), "{query}: {read}");
        assert!(excerpt(first, query).chars().count() <= SECTION_CHARS);
        // The control run, must 23: never cut mid-sentence.
        let said = excerpt(first, query);
        assert!(
            said.ends_with(['.', '!', '?', ':', ')', '`', '*'])
                || said.chars().count() < SECTION_CHARS,
            "{query}: …{}",
            said.chars()
                .rev()
                .take(60)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>()
        );
    }
}

/// The control run, must 23: a cut text ends at a sentence end.
#[test]
fn a_cut_ends_at_a_sentence() {
    assert_eq!(
        super::at_a_sentence_end("Pair them. A code shows. It turns pairing off after", true),
        "Pair them. A code shows."
    );
    assert_eq!(super::at_a_sentence_end("Whole text", false), "Whole text");
    assert_eq!(
        super::at_a_sentence_end("v1.2 is out\nand more", true),
        "v1.2 is out"
    );
}

/// 0.5.11 (must 48, Sam's Accounts screen): the tool gives a section as
/// plain sentences, every word kept and no mark left (a sub-heading run
/// into the text was read as part of the steps).
#[test]
fn the_tool_gives_a_section_as_plain_sentences() {
    let section = search("Add an app", 1).remove(0);
    let raw = excerpt(&section, "Add an app");
    let text = super::chunks::plain_text(&raw);
    for mark in ["##", "**", "](", "\n"] {
        assert!(!text.contains(mark), "{mark}: {text}");
    }
    assert!(text.starts_with("Add an app Choose Add an app"), "{text}");
    assert!(text.contains("A fresh app starts empty"), "{text}");
    let words = |t: &str| {
        t.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .count()
    };
    assert_eq!(words(&text), words(&link_texts(&raw)), "{text}");
}

/// J22's follow-up: each how-to of the capability matrix finds the
/// section that says how first, by its verb ("add a watch" → "Make a
/// watch", "add a Mac" → "Pair two Macs", "switch a session" → "Start
/// a switch", German words read as the guide's).
#[test]
fn each_how_to_finds_the_section_that_says_how() {
    for (query, page, heading) in [
        ("How do I add a account?", "accounts", "Add an app"),
        ("How do I add a app?", "accounts", "Add an app"),
        ("How do I add a project?", "projects", "Start a new project"),
        (
            "How do I add a session?",
            "sessions-and-the-terminal",
            "Start a session",
        ),
        ("How do I add a task?", "tasks", "Tasks"),
        ("How do I add a pool?", "pools", "Make a pool"),
        ("How do I make a pool?", "pools", "Make a pool"),
        ("How do I add a watch?", "watches", "Make a watch"),
        (
            "How do I add a reminder?",
            "reminders",
            "Remind me on a post",
        ),
        (
            "Wie kann ich eine Erinnerung setzen?",
            "reminders",
            "Remind me on a post",
        ),
        ("How do I add a move?", "moves", "Make a move"),
        ("How do I add a mac?", "fleet", "Pair two Macs"),
        (
            "How do I switch a session to another account?",
            "switching",
            "Start a switch",
        ),
        ("How do I open the Floor?", "the-floor", "Opening it"),
    ] {
        let found = search(query, SECTIONS);
        let first = found.first().unwrap();
        assert_eq!(
            (first.page, first.heading.as_str()),
            (page, heading),
            "{query}"
        );
    }
}

/// The words' fallback's calibration: each question's best chunks and
/// shares (`WORDS_FLOOR`, `WORDS_CLOSE`).
#[test]
#[ignore = "a calibration print: cargo test … guide::tests::guide_words_calibrate -- --ignored --nocapture"]
fn guide_words_calibrate() {
    let rows = [
        "can work move to my other account automatically?",
        "what happens when an account runs out?",
        "How do I add another Claude profile?",
        "How often do you create Bot reports?",
    ];
    for question in rows
        .iter()
        .chain(MEANT.iter().map(|(q, _)| q))
        .chain(NOT_GUIDE)
        .chain(NOT_GUIDE_MORE)
    {
        let top: Vec<String> = by_words(question, 3)
            .into_iter()
            .map(|(c, s)| format!("{s:.3} {}", place(&chunks()[c])))
            .collect();
        println!("{question}\n    {}", top.join("\n    "));
    }
}
