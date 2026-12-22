//! 0.5.10 (run 10 of the real-model gate: right answers the "can't read
//! / none of it" check sent back, then posted as worse fallbacks): a
//! "none", or a "no record of whether", that OUR lines hold is a fact,
//! never a denied read.
//!
//! - "I have no reminders set." over "Every one of your reminders (read
//!   by code, complete: 0): none".
//! - "I have no moves recorded." over the counts card's "moves 0".
//! - "I don't have a record of whether any process is stuck right now."
//!   over a complete listing of processes whose states are "left behind",
//!   "idle", "running" and "didn't stop", none "stuck", and our "AI
//!   Juggler doesn't record whether your 12 processes are open".
//!
//! Keyed on our lines only: the kind the sentence names (a listing's
//! noun, a card's word) and what our line says of it.

use super::super::read_back::figures::singular;
use crate::features::bot::check::{state_word, words};

/// One kind as our lines give it: its noun (singular), how many, its
/// line, and whether our lines say a state of it isn't kept.
struct Kind<'g> {
    noun: String,
    total: Option<u64>,
    line: &'g str,
    untracked: bool,
}

/// The kinds our lines in `given` count or list.
fn kinds(given: &str) -> Vec<Kind<'_>> {
    let mut out = Vec::new();
    for line in given.lines() {
        let trimmed = line.trim().trim_start_matches("- ");
        if let Some(rest) = trimmed.strip_prefix("Every one of your ")
            && let Some((noun, after)) = rest.split_once(" (read by code, complete: ")
        {
            let total = after
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .and_then(|n| n.parse().ok());
            out.push(Kind {
                noun: singular(noun),
                total,
                line,
                untracked: false,
            });
            continue;
        }
        // The counts card: "moves 0 · processes 12 · macs 0".
        for part in trimmed.split(" \u{b7} ") {
            let mut it = part.split_whitespace();
            if let (Some(noun), Some(n)) = (it.next(), it.next())
                && noun.chars().all(char::is_alphabetic)
                && let Ok(n) = n.parse::<u64>()
            {
                out.push(Kind {
                    noun: singular(noun),
                    total: Some(n),
                    line,
                    untracked: false,
                });
            }
        }
        // "AI Juggler doesn't record whether your 12 processes are open",
        // "AI Juggler keeps no stuck state for processes".
        for lead in ["doesn't record whether your ", "keeps no "] {
            if let Some(at) = line.find(lead) {
                let said = words(&line[at + lead.len()..]);
                for noun in said.iter().filter(|w| w.parse::<u64>().is_err()).take(6) {
                    out.push(Kind {
                        noun: singular(noun),
                        total: None,
                        line,
                        untracked: true,
                    });
                }
            }
        }
    }
    out
}

/// Whether what `text` says of none, or of a record not kept, our lines
/// in `given` hold.
pub(super) fn by_our_lines(text: &str, given: &str) -> bool {
    let said = words(text);
    let nouns: Vec<String> = said.iter().map(|w| singular(w)).collect();
    let zero = said.iter().any(|w| {
        matches!(
            w.as_str(),
            "no" | "none" | "0" | "zero" | "nothing" | "empty" | "any"
        )
    });
    let states: Vec<&String> = said.iter().filter(|w| state_word(w).is_some()).collect();
    kinds(given)
        .iter()
        .filter(|kind| nouns.contains(&kind.noun))
        .any(|kind| {
            (zero && kind.total == Some(0))
                || (kind.untracked
                    && (!states.is_empty()
                        || said.iter().any(|w| {
                            matches!(w.as_str(), "record" | "whether" | "track" | "keep" | "kept")
                        })))
                // A state our complete listing of the kind never says.
                || (!states.is_empty()
                    && kind.total.is_some_and(|n| n > 0)
                    && kind.line.contains("; no other ")
                    && states.iter().all(|s| !kind.line.to_lowercase().contains(s.as_str())))
        })
}

#[cfg(test)]
mod tests {
    /// 0.5.11 (the gate's 0.5.70 run, must 79, Apple's draft word for
    /// word): "none of the accounts keep a time of change" over the line
    /// what changed lately gives is a fact our lines hold, never a denied
    /// read; a kind the line doesn't name isn't.
    #[test]
    fn a_change_time_not_kept_is_held_by_our_line() {
        let given = "- What changed lately, newest first (read by code, why: asked):\n  - pool \u{201c}Release\u{201d} [r4] since 2:30 PM today\n  - AI Juggler keeps no time of change for any account, so none is in this list";
        assert!(super::by_our_lines(
            "I cannot determine which account changed most recently because none of the accounts in AI Juggler keep a time of change.",
            given
        ));
        assert!(super::by_our_lines(
            "AI Juggler doesn't keep when an account changes.",
            given
        ));
        assert!(!super::by_our_lines(
            "I don't keep which sessions finished.",
            given
        ));
    }
}
