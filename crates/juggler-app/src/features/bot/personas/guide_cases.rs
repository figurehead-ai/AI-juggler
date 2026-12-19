//! 0.5.9 (AJ-E3872, the coordinator's ruling "passages, not titles"):
//! must-pass rows 46–48 find the guide's section that answers them in the
//! request Bot builds, on each row's persona fixture and screen, before
//! any model writes a word: a selection miss fails here, offline. The
//! model is a fake that answers "8."; only its first request is read (the
//! smart context, within the 4K row's budget, as Apple's model gets it).
//!
//! - Offline (no embeddings): the passages rank by words, the fallback
//!   every engine without embeddings gets.
//! - On the real helper's embeddings (`AIJ_APPLE_AI_HELPER`, no model
//!   generation): the passages rank by meaning, as on this Mac.
//!
//! A question about the user's own records ("which session started
//! first") gets no passage.

use super::bank::{Case, Screen};
use super::harness::here_of;
use crate::features::ai::engine::{Request, Stop};
use crate::features::ai::run::{AiEngineStatusInfo, AiFailure, Generated};
use crate::features::bot::fake::Fake;
use crate::features::bot::model::BotModel;
use crate::features::bot::real_model_tests as rm;

/// Each row and what its section says that the request must carry (the
/// row's facts, in the guide's words).
const ROWS: &[(&str, &[&str])] = &[
    (
        "46",
        &["AI Juggler never switches for you", "Switch account"],
    ),
    (
        "47",
        &[
            "its sessions stop until that window resets",
            "Nothing is lost",
        ],
    ),
    (
        "48",
        &[
            "Choose Add an app on the Accounts page",
            "A fresh app starts empty",
        ],
    ),
];

/// Questions about the user's own records: no passage comes.
const NOT_GUIDE: &[&str] = &["which session started first"];

/// The first request `model` gets for `question` on `persona`'s fixture
/// and `screen`.
pub(super) fn first_request(
    model: &dyn Requests,
    persona: &str,
    screen: &Screen,
    question: &str,
) -> String {
    let fx = super::fixture(persona).unwrap();
    let mut input = rm::input(question, None);
    input.here = Some(here_of(&fx, screen));
    crate::features::bot::commands::bot_ask_with(&fx.state, &input, model.model()).unwrap();
    model.first_prompt()
}

/// A model whose first request is read back.
pub(super) trait Requests {
    fn model(&self) -> &dyn BotModel;
    fn first_prompt(&self) -> String;
}

impl Requests for Fake {
    fn model(&self) -> &dyn BotModel {
        self
    }

    fn first_prompt(&self) -> String {
        let requests = self.requests.borrow();
        requests
            .first()
            .map(|r| r.prompt.clone())
            .unwrap_or_default()
    }
}

/// The must-pass cases of `ROWS`, each with what its request must carry.
fn cases() -> Vec<(Case, &'static [&'static str])> {
    let all = super::bank::all();
    let out: Vec<(Case, &[&str])> = ROWS
        .iter()
        .flat_map(|(id, facts)| {
            all.iter()
                // The long-running fixture's copy of each row is the gate's (D-200).
                .filter(move |c| c.set == "must" && c.id == *id && c.persona != "longrun")
                .map(move |c| (c.clone(), *facts))
        })
        .collect();
    assert_eq!(out.len(), 8, "rows 46–48 on their personas and screens");
    out
}

/// Each case's first request with `model_for`'s fresh model: the facts
/// it misses, and whether a record question got a passage.
fn misses(model_for: &dyn Fn() -> Box<dyn Requests>) -> Vec<String> {
    let mut missed = Vec::new();
    for (case, facts) in cases() {
        let question = case.turns.last().unwrap();
        let model = model_for();
        let prompt = first_request(model.as_ref(), case.persona, &case.screen, question);
        if std::env::var_os("AIJ_SHOW_PROMPTS").is_some() {
            eprintln!(
                "--- {} {} {}\n{prompt}",
                case.id,
                case.persona,
                case.screen.label()
            );
        }
        for fact in facts {
            if !prompt.contains(fact) {
                let guide: Vec<&str> = prompt
                    .lines()
                    .filter(|l| l.contains("From the guide"))
                    .collect();
                missed.push(format!(
                    "{} {} {}: \u{201c}{fact}\u{201d} not in the request; its guide lines: {guide:#?}",
                    case.id,
                    case.persona,
                    case.screen.label()
                ));
            }
        }
    }
    for question in NOT_GUIDE {
        for persona in ["maya", "sam"] {
            let model = model_for();
            let prompt = first_request(model.as_ref(), persona, &Screen::Bot, question);
            if prompt.contains("From the guide") {
                missed.push(format!(
                    "{persona}: \u{201c}{question}\u{201d} got a passage"
                ));
            }
        }
    }
    missed
}

/// Offline, without embeddings: the words bring each row's section.
#[test]
fn rows_46_to_48_carry_their_guide_section_offline() {
    let missed = misses(&|| Box::new(Fake::new()));
    assert!(missed.is_empty(), "{missed:#?}");
}

/// The fake's generations with the real helper's embeddings (its
/// language recognizer off: the words read the language, as the fake's
/// do).
struct Embedded {
    fake: Fake,
    apple: crate::features::bot::fake::AppleHelper,
}

impl BotModel for Embedded {
    fn status(&self) -> AiEngineStatusInfo {
        let mut status = self.fake.status();
        status.engine = Some("apple_builtin (helper, guide cases)".to_owned());
        status
    }

    fn generate(&self, request: &Request, stop: &Stop) -> Result<Generated, AiFailure> {
        self.fake.generate(request, stop)
    }

    fn runs_steps(&self) -> bool {
        self.fake.runs_steps()
    }

    crate::features::bot::model::inner_model_reads!(apple);
}

impl Requests for Embedded {
    fn model(&self) -> &dyn BotModel {
        self
    }

    fn first_prompt(&self) -> String {
        self.fake.first_prompt()
    }
}

/// On the real helper's embeddings (no model generation): the meaning
/// brings each row's section.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … personas::guide_cases -- --ignored --nocapture"]
fn rows_46_to_48_carry_their_guide_section_by_meaning() {
    let missed = misses(&|| {
        Box::new(Embedded {
            fake: Fake::new(),
            apple: crate::features::bot::fake::AppleHelper::probed(
                "apple_builtin (guide cases)",
                false,
            ),
        })
    });
    assert!(missed.is_empty(), "{missed:#?}");
}
