//! D-157 (0.5.3): "This is wrong" reports as the next accuracy round's
//! cases. Every release runs a short accuracy round per AI job
//! (`docs/RELEASING.md`, "The AI jobs' accuracy round"); the reports the
//! user made on this Mac seed its cases.
//!
//! **Where they are:** `commands::record_wrong` (the feed's
//! summaries, the turn review and the digest's lines) and Bot's own (`bot_wrong_impl`) append
//! a `wrong` or `wrong_undone` event to the AI log's feedback stream,
//! subject `(kind, id)`; the feed's and the review's lines are in its
//! sidecar for 30 days, secrets masked, marked agent-written.
//!
//! **What this reads:** the reports still standing (the newest event per
//! subject is `wrong`; an Undo removes it), oldest first, each with its
//! words while they are kept: the lines for a summary or a review, the
//! question and the shown answer for one of Bot's. Read-only, from the
//! log and Bot's history on this Mac; nothing is sent anywhere. The local
//! export is `examples/wrong_cases.rs`, which writes them as JSON lines
//! for the harness (`docs/qa/evidence/AJ-E3709/harness/wrong_cases.py`).

use std::collections::BTreeMap;

use juggler_core::storage::memory::{AiLog, ChatHistory, MemoryError, Stream};

/// Events read at a time.
const PAGE: u32 = 500;

/// One standing "This is wrong" report.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct WrongCase {
    /// The AI job it is about (its field in the `models` section): `feed`,
    /// `review`, `digest` or `chat`; the subject's kind for one not known
    /// here.
    pub job: String,
    /// The subject's kind as recorded (`feed_line`, `turn_review`,
    /// `digest_line`, `chat_turn`).
    pub kind: String,
    /// The subject's id: the turn's key, or Bot's turn id.
    pub id: String,
    /// When the user marked it.
    pub at_ms: i64,
    /// The words it was about, while they are kept: the lines shown, or
    /// Bot's question and answer. `None` once they expired or were
    /// forgotten.
    pub words: Option<String>,
    /// The words are an agent's or a model's (never instructions).
    pub untrusted: bool,
}

/// The AI job a report's kind is about.
fn job_of(kind: &str) -> &str {
    match kind {
        "feed_line" => "feed",
        "turn_review" => "review",
        "digest_line" => "digest",
        "report_sentence" => "report",
        "chat_turn" => "chat",
        other => other,
    }
}

/// Every standing report in `log`, oldest first, with its words from the
/// sidecar or `chat` (Bot's turns).
///
/// # Errors
///
/// Storage failures.
pub fn wrong_cases(log: &AiLog<'_>, chat: &ChatHistory<'_>) -> Result<Vec<WrongCase>, MemoryError> {
    // The newest feedback event per subject: (seq, at, verb).
    let mut newest: BTreeMap<(String, String), (i64, i64, String)> = BTreeMap::new();
    let mut after = 0;
    loop {
        let page = log.read(Some(Stream::Feedback), after, PAGE)?;
        let Some(last) = page.last() else {
            break;
        };
        after = last.seq;
        for event in page {
            if let Some(subject) = event.subject {
                newest.insert(subject, (event.seq, event.at_ms, event.verb));
            }
        }
    }
    let mut cases = Vec::new();
    for ((kind, id), (seq, at_ms, verb)) in newest {
        if verb != "wrong" {
            continue;
        }
        let (words, untrusted) = if kind == "chat_turn" {
            let turn = chat.turn(&id)?.filter(|turn| !turn.redacted);
            let words = turn.map(|turn| match turn.shown {
                Some(shown) => format!("Q: {}\nA: {shown}", turn.question),
                None => format!("Q: {}", turn.question),
            });
            (words, true)
        } else {
            match log.sidecar(seq)? {
                Some(sidecar) => (Some(sidecar.body), sidecar.untrusted),
                None => (None, true),
            }
        };
        cases.push(WrongCase {
            job: job_of(&kind).to_owned(),
            kind,
            id,
            at_ms,
            words,
            untrusted,
        });
    }
    cases.sort_by_key(|case| case.at_ms);
    Ok(cases)
}

/// `cases` as JSON lines (one object a line), the harness's input.
#[must_use]
pub fn to_json_lines(cases: &[WrongCase]) -> String {
    cases
        .iter()
        .filter_map(|case| serde_json::to_string(case).ok())
        .map(|line| line + "\n")
        .collect()
}
