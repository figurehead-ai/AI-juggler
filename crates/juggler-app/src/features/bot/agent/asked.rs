//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §2.2, §3.2,
//! §3.3): what a run reads from the question by code before any step:
//! the kinds it asks about (the one kind registry), the goal's "Asked
//! about:" line, the specialist tools it routes in, and the capability
//! card's section.

use crate::features::ai::context::Piece;
use crate::features::ai::kinds::{self, Kind};

/// The kinds `question` asks about.
#[must_use]
pub fn kinds_of(question: &str) -> Vec<Kind> {
    kinds::asked(&crate::features::bot::check::words(question))
}

/// The goal's "Asked about: pools." line (none when the question names
/// no kind).
#[must_use]
pub fn line(question: &str) -> Option<String> {
    let asked = kinds_of(question);
    (!asked.is_empty()).then(|| {
        let keys: Vec<&str> = asked.iter().map(|k| kinds::spec(*k).key).collect();
        format!("Asked about: {}.", keys.join(", "))
    })
}

/// The capability card's section of a step.
#[must_use]
pub fn card_piece(card: &[String]) -> Piece {
    Piece {
        section: "card",
        heading: Some(
            "What AI Juggler holds now (counted by code; say these numbers as they are):"
                .to_owned(),
        ),
        items: card.to_vec(),
        ..Piece::default()
    }
}
