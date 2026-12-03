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

/// The specialist tools `question` routes in, at most three, in order: the
/// guide for a how-to question, the usage reading for a usage question,
/// this computer's facts for a question about now or this computer, then
/// its asked kinds' own (the registry's `routes`).
#[must_use]
pub fn routes(question: &str) -> [Option<&'static str>; 3] {
    let reading = crate::features::bot::question::read(question);
    let mut routes: Vec<&'static str> = Vec::new();
    if crate::features::bot::tools::guide::asks_how(question) {
        routes.push("guide");
    }
    if reading.usage.is_some() {
        routes.push("account_usage");
    }
    if reading.environment {
        routes.extend(["machine_status", "clock_env"]);
    }
    for kind in kinds_of(question) {
        routes.extend(kinds::spec(kind).routes.iter().copied());
    }
    let mut out = [None; 3];
    let mut at = 0;
    for route in routes {
        if at < out.len() && !out.contains(&Some(route)) {
            out[at] = Some(route);
            at += 1;
        }
    }
    out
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

#[cfg(test)]
mod tests {
    use super::*;

    /// §3.2, §3.3: a pools question names its kind and routes `pools`; a
    /// how-to question routes the guide first; a usage question its
    /// reading.
    #[test]
    fn the_question_s_kinds_and_routes_are_read_by_code() {
        assert_eq!(
            line("How many pools are there?").as_deref(),
            Some("Asked about: pools.")
        );
        assert_eq!(line("what is 3+5"), None);
        assert_eq!(routes("How many pools are there?")[0], Some("pools"));
        assert_eq!(
            routes("How do I create a pool?")[..2],
            [Some("guide"), Some("pools")]
        );
        assert_eq!(
            routes("which accounts are out of usage")[0],
            Some("account_usage")
        );
    }
}
