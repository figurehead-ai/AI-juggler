#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::features::ai::engine::{Request, Stop};
use crate::features::ai::run::{AiEngineState, AiEngineStatusInfo, AiFailure, Generated};
use crate::features::bot::fake::Fake;
use crate::features::bot::seed::{self, Here};
use crate::features::bot::tools::count::NEEDS_SECTION;

/// A fake embedding by the text's words, each word one of 256 places
/// (its letters summed): texts that share words are near; nothing else
/// is. Enough to test the scoring, never a model.
fn words_vector(text: &str) -> Embedding {
    let mut v = vec![0.0_f32; 256];
    for word in text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 2)
    {
        let at = word.bytes().map(usize::from).sum::<usize>() % 256;
        if let Some(x) = v.get_mut(at) {
            *x += 1.0;
        }
    }
    Embedding {
        sentence: v,
        words: None,
    }
}

fn fake_counting(embedded: &Rc<Cell<usize>>) -> Fake {
    let embedded = Rc::clone(embedded);
    Fake::new().with_embedder(Box::new(move |text| {
        embedded.set(embedded.get() + 1);
        words_vector(text)
    }))
}

#[test]
fn a_question_ranks_the_section_it_means_and_the_descriptions_are_embedded_once() {
    let embedded = Rc::new(Cell::new(0));
    let model = fake_counting(&embedded);
    let sections = seed::sections();
    let meaning = of(
        &model,
        &sections,
        "anything stuck or blocked for me",
        BotLang::En,
    )
    .unwrap();
    let (needs, clause) = meaning.margin("needs").unwrap();
    assert!(needs > seed::MEANS, "{needs}");
    assert!(clause.contains("blocked or stuck"), "{clause}");
    let first = embedded.get();
    assert!(
        first > sections.len(),
        "the descriptions' clauses were embedded"
    );
    let again = of(&model, &sections, "which account has room", BotLang::En).unwrap();
    assert_eq!(
        embedded.get(),
        first + 1,
        "only the question, the second time"
    );
    assert!(again.margin("accounts_room").unwrap().0 > seed::MEANS);
    assert!(again.margin("needs").unwrap().0 < 0.0);
}

#[test]
fn no_embeddings_or_another_language_rank_by_words_alone() {
    let sections = seed::sections();
    assert_eq!(
        of(&Fake::new(), &sections, "what needs me", BotLang::En),
        None
    );
    let model = fake_counting(&Rc::new(Cell::new(0)));
    assert_eq!(of(&model, &sections, "was braucht mich", BotLang::De), None);
    // Without a meaning the words still rank it.
    assert!(seed::seeded_by(&NEEDS_SECTION, "what needs me", Here::default(), None).is_some());
}

/// The meaning ranks a section the words miss, and a section the words
/// would bring is held back when the meaning says the question is about
/// something else.
#[test]
fn the_meaning_ranks_and_the_words_add() {
    let nowhere = Here::default();
    let near = Meaning::of_margins(&[("needs", 0.3, "anything you should look at")]);
    let why = seed::seeded_by(
        &NEEDS_SECTION,
        "is there anything urgent",
        nowhere,
        Some(&near),
    );
    assert_eq!(
        why.map(|w| w.said()).as_deref(),
        Some("the question reads like \u{201c}anything you should look at\u{201d}")
    );
    let far = Meaning::of_margins(&[("needs", -0.1, "attention")]);
    assert_eq!(
        seed::seeded_by(&NEEDS_SECTION, "what's a webhook", nowhere, Some(&far)),
        None
    );
    // The words add: a question that says it ranks with a middling margin.
    let middling = Meaning::of_margins(&[("needs", 0.05, "what is waiting on you")]);
    assert!(
        seed::seeded_by(
            &NEEDS_SECTION,
            "what is waiting on me",
            nowhere,
            Some(&middling)
        )
        .is_some()
    );
}

#[test]
fn a_description_is_split_into_its_clauses() {
    assert_eq!(
        clauses("Bot's model: the AI engine or model Bot runs on"),
        [
            "Bot's model: the AI engine or model Bot runs on",
            "Bot's model",
            "the AI engine or model Bot runs on"
        ]
    );
}

/// Apple's embeddings through the built helper, as Bot's turn asks them.
struct Helper {
    apple: crate::features::ai::engines::apple::Apple,
}

impl BotModel for Helper {
    fn status(&self) -> AiEngineStatusInfo {
        AiEngineStatusInfo {
            state: AiEngineState::Running,
            // Its own name: the fakes above keep their vectors under theirs.
            engine: Some("apple_builtin (the built helper)".to_owned()),
            ..AiEngineStatusInfo::default()
        }
    }

    fn generate(&self, _request: &Request, _stop: &Stop) -> Result<Generated, AiFailure> {
        Err(AiFailure::TimedOut)
    }

    fn embed(&self, texts: &[String], language: &str) -> Result<Vec<Embedding>, String> {
        use crate::features::ai::engine::AiEngine;
        self.apple
            .embed(
                texts,
                language,
                &Stop::at(Instant::now() + std::time::Duration::from_secs(5)),
            )
            .map_err(|e| format!("{e:?}"))
    }
}

/// The coordinator's phrasings, none of them in the bank or in a
/// description: what must bring what needs the user, and what must not;
/// and the embedding's time per question (p50, p90) on this Mac.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … meaning::tests::apple -- --ignored --nocapture"]
fn apple_embeddings_rank_needs_on_phrasings_never_seen() {
    let helper = std::env::var_os("AIJ_APPLE_AI_HELPER")
        .map(std::path::PathBuf::from)
        .expect("AIJ_APPLE_AI_HELPER names the built helper");
    let model = Helper {
        apple: crate::features::ai::engines::apple::Apple::with_program(Some(helper)),
    };
    use crate::features::ai::engine::AiEngine;
    model.apple.probe();
    let sections = seed::sections();
    let texts: Vec<String> = sections.iter().flat_map(|s| clauses(s.label)).collect();
    let embedded = model.embed(&texts, "en").expect("the helper embeds");
    let none: Vec<&String> = texts
        .iter()
        .zip(&embedded)
        .filter(|(_, e)| e.sentence.is_empty())
        .map(|(t, _)| t)
        .collect();
    assert!(none.is_empty(), "every clause has a vector: {none:?}");
    let must = [
        "is there anything urgent",
        "what should I do next",
        "anything blocking me",
    ];
    let must_not = ["what's a webhook", "how many pools", "ok cool"];
    // The coordinator's fourth, vague: macOS's embedding puts it at a
    // margin of 0.07, as near as "is the feed thing done?" (0.07) and
    // "tell me a joke" (0.07). The bar isn't lowered for it (that would
    // bring the needs to those); it is said, not asserted.
    let vague = ["whats up with my stuff"];
    let mut times: Vec<u64> = Vec::new();
    let mut missed: Vec<String> = Vec::new();
    for (asked, wanted) in must
        .iter()
        .map(|q| (q, Some(true)))
        .chain(must_not.iter().map(|q| (q, Some(false))))
        .chain(vague.iter().map(|q| (q, None)))
    {
        let meaning = of(&model, &sections, asked, BotLang::En).expect("embeddings");
        let ranked =
            seed::seeded_by(&NEEDS_SECTION, asked, Here::default(), Some(&meaning)).is_some();
        let (margin, clause) = meaning.margin("needs").unwrap();
        println!("{asked:32} needs margin {margin:+.3} ({clause}) ranked {ranked}");
        if wanted.is_some_and(|w| w != ranked) {
            missed.push(format!("{asked}: ranked {ranked}, margin {margin:+.3}"));
        }
    }
    // The coordinator's round after C–H: a question about one Account,
    // named loosely, brings the Accounts' room.
    for asked in [
        "how much is left on my claude",
        "is the business one out",
        "when does my codex reset",
    ] {
        let meaning = of(&model, &sections, asked, BotLang::En).expect("embeddings");
        let account = &crate::features::bot::ready::ACCOUNTS;
        // The user's own Accounts' names and tools join the words.
        let names: Vec<String> = ["personal", "max", "claude", "business", "plus", "codex"]
            .map(str::to_owned)
            .to_vec();
        let ranked =
            seed::seeded_naming(account, asked, Here::default(), Some(&meaning), &names).is_some();
        let (margin, clause) = meaning.margin(account.key).unwrap();
        println!("{asked:32} room margin {margin:+.3} ({clause}) ranked {ranked}");
        if !ranked {
            missed.push(format!("{asked}: room not ranked, margin {margin:+.3}"));
        }
    }
    // The time of a question's embedding once the descriptions are kept.
    for _ in 0..5 {
        for asked in must.iter().chain(&must_not) {
            times.push(of(&model, &sections, asked, BotLang::En).unwrap().took_ms);
        }
    }
    times.sort_unstable();
    let at = |q: usize| times[(times.len() * q / 100).min(times.len() - 1)];
    println!(
        "embed per question: p50 {} ms, p90 {} ms, max {} ms ({} asks)",
        at(50),
        at(90),
        times.last().unwrap(),
        times.len()
    );
    assert!(at(90) <= 150, "p90 {} ms", at(90));
    assert!(missed.is_empty(), "{missed:#?}");
}
