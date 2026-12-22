//! 0.5.11: how an answer that cites no record reads as a run-on, the
//! measure the loop sends a draft back on once (`ending.rs`) and the
//! persona bank's review file reads.

use super::answer::Checked;

/// The most words one sentence of an answer that cites no record says
/// before it reads as a run-on ([`runs_on`]).
pub const RUN_ON_WORDS: usize = 60;
/// The most words such an answer says in all.
pub const RUN_ON_TOTAL: usize = 100;
/// 0.5.11 (D-200: code never cuts the model's answer; the four-sentence
/// cut of a plain reply is gone): the most sentences such an answer says,
/// the answer and three facts, as the instructions ask
/// ([`super::prompt::SHAPE_RULE`] and [`super::answer::Refusal::RunOn`]'s
/// note). A longer one goes back once; what comes back is shown whole.
pub const RUN_ON_SENTENCES: usize = 4;

/// 0.5.11 (the maintainer's complaint: "How often do you create bot
/// reports?" came back as one paragraph of about 130 words, eight facts
/// joined by "; "): whether an answer that cites no record is hard to
/// read: a sentence over [`RUN_ON_WORDS`], one that strings facts
/// together with two or more "; ", more than [`RUN_ON_SENTENCES`]
/// sentences, or more than [`RUN_ON_TOTAL`] words in all. Only a shape:
/// its facts were checked like any other answer's. A structured answer
/// with rows (a list, a which) is never held to it (0.5.9). A plain reply
/// always is (`plain`; 0.5.11, #312: with the cut gone, plain replies
/// citing records shipped as 160-word walls, cut off by the model's own
/// limit): the rows under it don't make its text a list.
#[must_use]
pub fn runs_on(checked: &Checked, plain: bool) -> bool {
    (plain || (checked.general && checked.rows.is_empty()))
        && run_on(checked.parts.iter().map(|p| p.text.as_str())).is_some()
}

/// Why `sentences` read as a run-on, in plain words ([`runs_on`]'s
/// measure; the persona bank's review file says it beside an answer).
#[must_use]
pub fn run_on<'a>(sentences: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let mut total = 0;
    let mut count = 0;
    let mut why = None;
    for text in sentences {
        let words = text.split_whitespace().count();
        total += words;
        count += 1;
        if why.is_some() {
            continue;
        }
        if words > RUN_ON_WORDS {
            why = Some(format!("a sentence of {words} words"));
        } else if text.matches("; ").count() >= 2 {
            why = Some("facts strung together with \u{201c};\u{201d}".to_owned());
        }
    }
    why.or_else(|| (total > RUN_ON_TOTAL).then(|| format!("{total} words in all")))
        .or_else(|| (count > RUN_ON_SENTENCES).then(|| format!("{count} sentences")))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::*;
    use crate::features::bot::dto::{BotRowKind, BotState, BotWrittenPart};

    fn checked(texts: &[&str], with_rows: bool) -> Checked {
        let rows = if with_rows {
            vec![crate::features::bot::world::tests_support::row(
                BotRowKind::Session,
                "login-flow",
                Some(BotState::AsksYou),
            )]
        } else {
            Vec::new()
        };
        Checked {
            parts: texts
                .iter()
                .map(|t| BotWrittenPart {
                    text: (*t).to_owned(),
                    cites: Vec::new(),
                })
                .collect(),
            general: rows.is_empty(),
            rows,
        }
    }

    /// #312 (0.5.200: "what happened overnight" shipped as nine sentences
    /// over its linked rows, cut off at the end): with the cut gone, a
    /// plain reply past four sentences goes back once, rows or not; a
    /// structured answer with rows stays a list (0.5.9).
    #[test]
    fn a_long_plain_reply_goes_back_whether_or_not_rows_show_under_it() {
        let long = [
            "The task changelog became ready.",
            "Two tasks were blocked.",
            "The pool Release 3.2 started.",
            "The session e2e-flake hit its limit.",
            "The session login-flow is waiting on you.",
        ];
        assert_eq!(run_on(long), Some("5 sentences".to_owned()));
        assert!(runs_on(&checked(&long, true), true), "plain, rows under it");
        assert!(runs_on(&checked(&long, false), true), "plain, no rows");
        assert!(
            runs_on(&checked(&long, false), false),
            "an answer citing nothing"
        );
        assert!(!runs_on(&checked(&long, true), false), "a structured list");
        let short = &long[..4];
        assert!(
            !runs_on(&checked(short, true), true),
            "four sentences read fine"
        );
    }
}
