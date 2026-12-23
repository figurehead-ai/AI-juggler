//! Bot v3 §3.6 (the reviewer's ruling: a figure an earlier turn was given
//! is held while it is still true, read again by its record's key):
//! **each answered turn's given lines that hold a figure, kept with the
//! key of what each line came from**, in memory, per conversation, for
//! the last few turns.
//!
//! A follow-up ("and on which days?") may say a figure only the last turn
//! was given ("3 of them on 3 days in the last 7 days"). Before the tiers
//! trust it, the line is read again by its key
//! ([`crate::features::bot::agent`]'s answer step): the same now, it is
//! held; changed, the draft gets a note quoting the line as it is now;
//! unreadable, a note. Nothing here is stored on disk: the lines are what
//! the request said, kept only while the app runs.

use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex};

use crate::features::ai::tools::RefKind;
use crate::features::bot::agent::judged::record::Line;

/// How many answered turns of a conversation keep their lines.
pub const TURNS_KEPT: usize = super::talked::RECENT;
/// The most lines one turn keeps.
pub const LINES_KEPT: usize = 60;
/// The most conversations kept.
pub const CONVERSATIONS_KEPT: usize = 32;

/// Where a given line came from: what reading it again reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A record's line (`rN: account “Work Max”, …`): the record, by its
    /// kind and id.
    Record {
        /// Its kind.
        kind: RefKind,
        /// Its id.
        id: String,
    },
    /// A line of the user block, by the world-model nodes it names and
    /// its lead (the words before its first colon).
    You {
        /// The nodes it names, in its order.
        nodes: Vec<String>,
        /// Its lead.
        lead: String,
    },
    /// Any other line (the smart context's, a tool's facts, the card's),
    /// by its lead.
    Line {
        /// Its lead.
        lead: String,
    },
}

/// One line an earlier turn was given, and where it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GivenBefore {
    /// Where it came from.
    pub source: Source,
    /// The line, as that turn's request said it.
    pub line: Line,
}

/// One answered turn's lines.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TurnLines {
    turn: String,
    lines: Vec<GivenBefore>,
}

/// A conversation's key and its kept turns.
type Kept = (String, VecDeque<TurnLines>);

/// Every conversation's kept turns, the most recently used last.
static KEPT: LazyLock<Mutex<VecDeque<Kept>>> = LazyLock::new(|| Mutex::new(VecDeque::new()));

/// A line's lead: its words before the first colon (a list mark and a
/// handle off), else before its first digit; at most 80 characters.
#[must_use]
pub fn lead(text: &str) -> String {
    let t = text.trim_start_matches(['-', '*', ' ']);
    let t = match t.split_once(": ") {
        Some((h, rest)) if h.starts_with('r') && h[1..].chars().all(|c| c.is_ascii_digit()) => rest,
        _ => t,
    };
    let end = t
        .find(':')
        .or_else(|| t.find(|c: char| c.is_ascii_digit()))
        .unwrap_or(t.len());
    t[..end].trim().chars().take(80).collect()
}

/// Keeps `turn`'s lines for the conversation `topic`: the newest
/// [`TURNS_KEPT`] turns of the newest [`CONVERSATIONS_KEPT`]
/// conversations, at most [`LINES_KEPT`] lines a turn.
pub fn keep(topic: &str, turn: &str, mut lines: Vec<GivenBefore>) {
    if topic.is_empty() {
        return;
    }
    lines.truncate(LINES_KEPT);
    let Ok(mut kept) = KEPT.lock() else { return };
    let mut turns = kept
        .iter()
        .position(|(t, _)| t == topic)
        .and_then(|at| kept.remove(at))
        .map(|(_, turns)| turns)
        .unwrap_or_default();
    turns.retain(|t| t.turn != turn);
    turns.push_back(TurnLines {
        turn: turn.to_owned(),
        lines,
    });
    while turns.len() > TURNS_KEPT {
        turns.pop_front();
    }
    kept.push_back((topic.to_owned(), turns));
    while kept.len() > CONVERSATIONS_KEPT {
        kept.pop_front();
    }
}

/// The lines the conversation `topic`'s kept turns were given, oldest
/// turn first; none for a conversation not kept.
#[must_use]
pub fn of(topic: &str) -> Vec<GivenBefore> {
    let Ok(kept) = KEPT.lock() else {
        return Vec::new();
    };
    kept.iter()
        .find(|(t, _)| t == topic)
        .map(|(_, turns)| turns.iter().flat_map(|t| t.lines.clone()).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::bot::agent::judged::record::Section;

    fn given(text: &str) -> GivenBefore {
        GivenBefore {
            source: Source::Line { lead: lead(text) },
            line: Line {
                section: Section::Top,
                text: text.to_owned(),
                frames: Vec::new(),
                parent: String::new(),
            },
        }
    }

    #[test]
    fn a_lead_is_the_words_before_the_first_colon_or_figure() {
        assert_eq!(
            lead("- r3: account \u{201c}Work\u{201d}: 32% used"),
            "account \u{201c}Work\u{201d}"
        );
        assert_eq!(lead("- You opened web 3 times"), "You opened web");
        assert_eq!(lead("Running now: 1 session"), "Running now");
    }

    #[test]
    fn a_conversation_keeps_its_newest_turns_only() {
        let topic = "given-before-test-newest";
        for n in 0..=TURNS_KEPT {
            keep(
                topic,
                &format!("t{n}"),
                vec![given(&format!("Line {n}: {n} days"))],
            );
        }
        let texts: Vec<String> = of(topic).into_iter().map(|g| g.line.text).collect();
        let want: Vec<String> = (1..=TURNS_KEPT)
            .map(|n| format!("Line {n}: {n} days"))
            .collect();
        assert_eq!(texts, want);
        assert!(of("given-before-test-none").is_empty());
    }
}
