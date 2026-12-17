//! AJ-E3819 R1, ADR-0037 §5.4: **the conversation ledger, built by code**
//! from the topic's kept turns at each assembly, the `conversation`
//! section of the context core's `BotStep` row (ADR-0040 §2.4). It is a
//! pure function of the turns, so it is exact, free, and nothing to forget
//! on its own: a forgotten turn (redacted) leaves it at once.
//!
//! - **Subjects in play:** the records earlier turns found or were asked
//!   about, newest first, by kind and name, so "is it done yet?" has its
//!   "it" in view.
//! - **Asked, one line per earlier turn:** the question in the user's own
//!   words (at most [`QUESTION_WORDS`]), and what came of it by kind and
//!   count ("found 2 sessions"). **No states and no answer content:** what
//!   an earlier answer said may have changed, so a follow-up looks again
//!   (ADR-0037 §3).
//! - **Set in this conversation:** a memory kept or a watch set, said by
//!   kind only.
//! - Newest lines first, at most [`ASKED_LINES`]; older ones fold into one
//!   counted line ("and 6 earlier questions").

use juggler_core::storage::memory::Turn;

use super::dto::{BotOutcome, BotRowInfo, BotRowKind};
use super::history::Meta;
use crate::features::ai::tools::RefKind;

/// How many of the topic's turns the ledger reads.
pub const TURNS: u32 = 12;
/// The most "asked" lines; older turns fold into one counted line.
pub const ASKED_LINES: usize = 6;
/// The most of the user's words kept from one question.
pub const QUESTION_WORDS: usize = 20;
/// The most subjects named.
const SUBJECTS: usize = 8;

/// A record kind's word, one and many.
const fn kind_words(kind: BotRowKind) -> (&'static str, &'static str) {
    match kind {
        BotRowKind::Session => ("session", "sessions"),
        BotRowKind::Task => ("task", "tasks"),
        BotRowKind::Account => ("Account", "Accounts"),
        BotRowKind::Memory => ("memory", "memories"),
        BotRowKind::FeedItem => ("feed post", "feed posts"),
        BotRowKind::Pool => ("pool", "pools"),
        BotRowKind::App => ("App", "Apps"),
        BotRowKind::Project => ("project", "projects"),
    }
}

/// The question, on one line, at most [`QUESTION_WORDS`] words.
fn question_words(question: &str) -> String {
    let words: Vec<&str> = question.split_whitespace().collect();
    let mut out = words
        .iter()
        .take(QUESTION_WORDS)
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    if words.len() > QUESTION_WORDS {
        out.push('\u{2026}');
    }
    out
}

/// "2 sessions, 1 task", from the rows a turn kept (kinds and counts only).
fn found(rows: &[BotRowInfo]) -> String {
    let mut counts: Vec<(BotRowKind, usize)> = Vec::new();
    for row in rows.iter().filter(|r| r.kind != BotRowKind::Memory) {
        match counts.iter_mut().find(|(kind, _)| *kind == row.kind) {
            Some((_, n)) => *n += 1,
            None => counts.push((row.kind, 1)),
        }
    }
    counts
        .iter()
        .map(|(kind, n)| {
            let (one, many) = kind_words(*kind);
            format!("{n} {}", if *n == 1 { one } else { many })
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// What came of a turn, by kind and count only.
fn came_of(turn: &Turn, rows: &[BotRowInfo]) -> String {
    let outcome =
        serde_json::from_value::<BotOutcome>(serde_json::Value::String(turn.outcome.clone())).ok();
    match outcome {
        Some(BotOutcome::Remembered) => "set in this conversation: a memory kept".to_owned(),
        Some(BotOutcome::WatchSet) => "set in this conversation: a watch".to_owned(),
        Some(BotOutcome::General) => "a general answer, no records".to_owned(),
        Some(BotOutcome::Refused | BotOutcome::Failed | BotOutcome::Stopped) => {
            "not answered".to_owned()
        }
        _ => {
            let found = found(rows);
            if found.is_empty() {
                "found nothing".to_owned()
            } else {
                format!("found {found}")
            }
        }
    }
}

/// The ledger of `turns` (the topic's kept turns, newest first), as the
/// `conversation` section's items, most useful first: the subjects in
/// play, then one line per earlier question, newest first, then the fold.
#[must_use]
pub fn lines(turns: &[Turn]) -> Vec<String> {
    let kept: Vec<&Turn> = turns.iter().filter(|t| !t.redacted).collect();
    let mut subjects: Vec<String> = Vec::new();
    let mut asked = Vec::new();
    for turn in &kept {
        let rows: Vec<BotRowInfo> = serde_json::from_str(&turn.cites).unwrap_or_default();
        let meta: Meta = serde_json::from_str(&turn.entities).unwrap_or_default();
        let named = meta
            .refs
            .iter()
            .map(|r| (r.name.clone(), r.kind.word()))
            .chain(
                rows.iter()
                    .filter(|r| r.kind != BotRowKind::Memory && !r.name_hidden)
                    .map(|r| (r.title.clone(), RefKind::of_row(r.kind).word())),
            );
        for (name, kind) in named {
            let line = format!("\u{201c}{}\u{201d} ({kind})", name.replace('\n', " "));
            if !name.trim().is_empty() && !subjects.contains(&line) {
                subjects.push(line);
            }
        }
        if asked.len() < ASKED_LINES {
            asked.push(format!(
                "Asked \u{201c}{}\u{201d} \u{00b7} {}",
                question_words(&turn.question),
                came_of(turn, &rows)
            ));
        }
    }
    let mut out = Vec::new();
    subjects.truncate(SUBJECTS);
    if !subjects.is_empty() {
        out.push(format!("{SUBJECTS_LEAD}{}", subjects.join(" \u{00b7} ")));
    }
    out.extend(asked);
    let earlier = kept.len().saturating_sub(ASKED_LINES);
    if earlier > 0 {
        out.push(format!(
            "and {earlier} earlier {}",
            if earlier == 1 {
                "question"
            } else {
                "questions"
            }
        ));
    }
    out
}

/// 0.5.7: the ledger of the turns older than the newest `recent` kept
/// ones (those go in whole, with their answers, as the thread's recent
/// exchanges: [`super::talked`]), its questions only: the records talked
/// about are the thread's, read again from the records now.
#[must_use]
pub fn older(turns: &[Turn], recent: usize) -> Vec<String> {
    let mut seen = 0;
    let rest: Vec<Turn> = turns
        .iter()
        .skip_while(|t| {
            if seen < recent {
                if !t.redacted {
                    seen += 1;
                }
                true
            } else {
                false
            }
        })
        .cloned()
        .collect();
    lines(&rest)
        .into_iter()
        .filter(|l| !l.starts_with(SUBJECTS_LEAD))
        .collect()
}

/// 0.5.10 (AJ-E3886's overlap): the questions the history and the ledger
/// already give the model (the newest `recent` kept turns whole, then
/// the next [`ASKED_LINES`] as "Asked …"), so the smart context doesn't
/// repeat them as "earlier you asked …".
#[must_use]
pub fn covered(turns: &[Turn], recent: usize) -> Vec<String> {
    turns
        .iter()
        .filter(|t| !t.redacted)
        .take(recent + ASKED_LINES)
        .map(|t| t.question.clone())
        .collect()
}

/// The subjects line starts with this.
const SUBJECTS_LEAD: &str = "Records in play: ";

#[cfg(test)]
#[path = "ledger_tests.rs"]
mod tests;
