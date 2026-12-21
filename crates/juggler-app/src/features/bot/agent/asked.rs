//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §2.2, §3.2,
//! §3.3): the capability card's section. 0.5.11 (no keyword routing):
//! nothing here reads the question's kind words; the "Asked about:" line,
//! the other-kind check and the kinds a question names are gone, and the
//! model reads the kind from the question.

use crate::features::ai::context::Piece;

/// The counts' block heading (the gate on slices 2-4: under "say these
/// numbers as they are" 75 of 253 replies read them out, asked or not).
pub const COUNTS: &str = "<counts> (how many of each kind AI Juggler holds, counted by code: data for a question about how many)";
/// The line that closes it.
pub const COUNTS_END: &str = "</counts>";

/// The capability card's section of a step: the counts as a `<counts>`
/// block of data, then the model line. 0.5.8 (the gate: "what is 3+5",
/// its card cut to the model line, still under "say these numbers as
/// they are", drafted "You have 8 accounts."): a card with no counts (one
/// not about amounts, by its meaning) gets no heading.
#[must_use]
pub fn card_piece(card: &[String]) -> Piece {
    // 0.5.9: a run given its facts holds no card, and no heading for one.
    if card.is_empty() {
        return Piece {
            section: "card",
            ..Piece::default()
        };
    }
    let model = |line: &String| line.starts_with("Bot runs on");
    if card.iter().all(model) {
        return Piece {
            section: "card",
            items: card.to_vec(),
            ..Piece::default()
        };
    }
    let mut items: Vec<String> = card.iter().filter(|l| !model(l)).cloned().collect();
    items.push(COUNTS_END.to_owned());
    items.extend(card.iter().filter(|l| model(l)).cloned());
    Piece {
        section: "card",
        heading: Some(COUNTS.to_owned()),
        items,
        ..Piece::default()
    }
}
