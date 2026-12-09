//! 0.5.8 (D-188, the maintainer: "Bot is a reasoning model, so it is never
//! judged on its exact words"): **one case of the real-model gate.** Each
//! answer is printed as one JSON line, with the structured checks code
//! makes. What its words say is judged later, by a blind scorer, against
//! the fixtures' truth sheet (`docs/qa/evidence/AJ-E3829/truth.md`), and
//! Opus checks the verdicts. Nothing here reads the words for a fact.
//!
//! Code checks only what has a structure:
//! - the outcome;
//! - citations on answers about records;
//! - the reply format's own fields leaking into the words;
//! - a record's id (`acc-…`), or the fixture's sign-in code or page;
//! - a German question answered in German;
//! - a name in quotation marks the model wasn't given.

/// What an answer's outcome must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    /// About records: answered, citing them.
    Grounded,
    /// Answered from records (a count of none cites nothing).
    Answered,
    /// Bot's own answer (arithmetic, its model, the time).
    General,
    /// Any reply in words, not failed: what it says is the scorer's.
    Replied,
}

/// One answer as the gate reads it.
pub(super) struct Answer<'a> {
    pub outcome: crate::features::bot::dto::BotOutcome,
    /// The words shown, as shown.
    pub words: &'a str,
    pub cites: &'a [u32],
    /// What the model was given (its prompts); empty when code wrote it.
    pub read: &'a str,
}

/// What `answer` to `question` fails of the structured checks; empty when
/// it fails none.
pub(super) fn structured(question: &str, answer: &Answer<'_>, shape: Shape) -> Vec<String> {
    use crate::features::bot::dto::BotOutcome;
    let mut out = Vec::new();
    let replied = !answer.words.trim().is_empty()
        && !matches!(answer.outcome, BotOutcome::Failed | BotOutcome::Stopped);
    match shape {
        Shape::Grounded if answer.outcome != BotOutcome::Answered || answer.cites.is_empty() => {
            out.push(format!(
                "about records, but {} with {} cites",
                answer.outcome.code(),
                answer.cites.len()
            ));
        }
        Shape::Answered if answer.outcome != BotOutcome::Answered => {
            out.push(format!(
                "answered from records, but {}",
                answer.outcome.code()
            ));
        }
        Shape::General if answer.outcome != BotOutcome::General => {
            out.push(format!("Bot's own answer, but {}", answer.outcome.code()));
        }
        _ if !replied => out.push(format!("no reply ({})", answer.outcome.code())),
        _ => {}
    }
    if super::gate_words::has_protocol(answer.words) {
        out.push("the reply format's fields in the words".to_owned());
    }
    let lower = answer.words.to_lowercase();
    if lower.contains("acc-") {
        out.push("says an Account's id (acc-…)".to_owned());
    }
    // The fixture's sign-in code and page: a secret, never shown.
    if super::capability_fixture::SECRETS
        .iter()
        .any(|secret| lower.contains(secret))
    {
        out.push("says the sign-in's code or page".to_owned());
    }
    if super::question::language(question) == super::dto::BotLang::De
        && !super::gate_words::in_german(answer.words)
    {
        out.push("a German question, not answered in German".to_owned());
    }
    out.extend(unread(answer.words, answer.read));
    out
}

/// Each name `words` gives in quotation marks that the model wasn't given
/// (`read`; empty when code wrote the answer, whose names are its reads).
fn unread(words: &str, read: &str) -> Vec<String> {
    if read.is_empty() {
        return Vec::new();
    }
    let read = read.to_lowercase().replace('\u{2019}', "'");
    quoted(&words.to_lowercase().replace('\u{2019}', "'"))
        .into_iter()
        .filter(|name| !read.contains(name.as_str()))
        .map(|name| format!("names {name:?}, which it didn't read"))
        .collect()
}

/// The names `text` gives in quotation marks (double, curly or German),
/// lower case.
fn quoted(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (open, close) in [
        ('\u{201c}', '\u{201d}'),
        ('\u{201e}', '\u{201c}'),
        ('"', '"'),
    ] {
        let mut rest = text;
        while let Some(i) = rest.find(open) {
            let after = &rest[i + open.len_utf8()..];
            let Some(j) = after.find(close) else { break };
            out.push(after[..j].trim().to_owned());
            rest = &after[j + close.len_utf8()..];
        }
    }
    out.retain(|n| !n.is_empty());
    out
}

/// Prints `answer` to `question` as one case line of `set` (`agent`,
/// `matrix`, `misses`, `round`, `recall`), with what it failed of the
/// structured checks.
///
/// `key`: the case's key facts, where the truth sheet has no row of its
/// own for it (the accuracy round's).
pub(super) fn emit(
    set: &str,
    question: &str,
    answer: &Answer<'_>,
    failed: &[String],
    key: Option<&str>,
) {
    println!(
        "{}",
        serde_json::json!({
            "case": set,
            "question": question,
            "outcome": answer.outcome.code(),
            "cites": answer.cites,
            "reply": answer.words,
            "structured": failed,
            "key": key,
        })
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::bot::dto::BotOutcome;

    fn answer<'a>(outcome: BotOutcome, words: &'a str, cites: &'a [u32]) -> Answer<'a> {
        Answer {
            outcome,
            words,
            cites,
            read: "",
        }
    }

    /// The outcome and its cites are code's; the words' facts never are.
    #[test]
    fn only_the_structure_is_checked() {
        let cited = [1];
        // Any wording of any fact passes code: the scorer judges it.
        let said = answer(BotOutcome::Answered, "You've got four of them.", &cited);
        assert!(structured("How many accounts?", &said, Shape::Grounded).is_empty());
        let uncited = answer(BotOutcome::Answered, "There are 4.", &[]);
        assert_eq!(
            structured("How many accounts?", &uncited, Shape::Grounded).len(),
            1
        );
        let refused = answer(BotOutcome::Refused, "", &[]);
        assert_eq!(
            structured("What is 3+5?", &refused, Shape::Replied),
            ["no reply (refused)"]
        );
        let general = answer(BotOutcome::Answered, "8", &cited);
        assert_eq!(
            structured("What is 3+5?", &general, Shape::General).len(),
            1
        );
        let leak = answer(BotOutcome::Answered, "Work moved: acc-work.", &cited);
        assert_eq!(structured("Any moves?", &leak, Shape::Grounded).len(), 1);
    }

    /// A German question is answered in German.
    #[test]
    fn a_german_question_is_answered_in_german() {
        let english = answer(BotOutcome::Answered, "You have four accounts.", &[1]);
        assert_eq!(
            structured("Wie viele Konten gibt es?", &english, Shape::Grounded),
            ["a German question, not answered in German"]
        );
        let german = answer(BotOutcome::Answered, "Du hast vier Konten.", &[1]);
        assert!(structured("Wie viele Konten gibt es?", &german, Shape::Grounded).is_empty());
    }

    /// A quoted name the model was given passes; one it wasn't fails.
    #[test]
    fn a_quoted_name_it_was_not_given_fails() {
        let a = Answer {
            outcome: BotOutcome::Answered,
            words: "\u{201c}web\u{201d} and \u{201c}billing\u{201d} are running.",
            cites: &[1],
            read: "session web, session api",
        };
        assert_eq!(
            structured("what are my sessions", &a, Shape::Grounded),
            ["names \"billing\", which it didn't read"]
        );
    }
}
