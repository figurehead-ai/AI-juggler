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

/// 0.5.8: whether `parts` speak of kinds of record (the one kind
/// registry), every one of them other than those `question` asks about.
/// A reply naming no kind, or the asked one, stands. A check on the
/// draft, not a route: the loop and its reads are the same either way.
#[must_use]
pub fn speaks_of_other_kinds(
    parts: &[crate::features::bot::dto::BotWrittenPart],
    question: &str,
) -> bool {
    let words = crate::features::bot::check::words;
    let asked = kinds::asked(&words(question));
    if asked.is_empty() {
        return false;
    }
    let spoken: Vec<kinds::Kind> = parts
        .iter()
        .flat_map(|p| kinds::named(&words(&p.text)))
        .collect();
    !spoken.is_empty()
        && !spoken
            .iter()
            .any(|k| asked.contains(k) || asked.iter().any(|a| kinds::spec(*a).within.contains(k)))
}
