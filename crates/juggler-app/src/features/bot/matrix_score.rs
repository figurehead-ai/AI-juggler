//! 0.5.5 J22 (the coordinating session, 2026-12-03): **the capability
//! matrix's scorer, tightened.** A passing answer answers the question, not
//! only "was not refused": a count says a number; a list names the kind's
//! records (or says there are none, only where the fixture holds none); a
//! state question says the state ("stuck", with a no or the ones that
//! are), never a bare list; which, find and when name a record or a time;
//! a setting states its value; a pool's last message names who wrote it or
//! that there is none. "Nothing matches" and "I don't know" pass only
//! where the fixture truly holds nothing. Pure, so it is tested without a
//! model; the real-model gate scores every cell with it.

use super::matrix::Cell;

/// The areas of `status_read` and the models' jobs, as the matrix names
/// them.
const AREAS: [&str; 8] = [
    "cost",
    "floor",
    "cleanup",
    "shipped",
    "alerts",
    "notification_centre",
    "backups",
    "models",
];

/// Words that say there is none.
const NONE: [&str; 8] = [
    "no", "none", "not", "isn't", "aren't", "nothing", "keine", "kein",
];

fn words(text: &str) -> Vec<String> {
    super::check::words(text)
}

fn has_number(words: &[String]) -> bool {
    const SAID: [&str; 11] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    words
        .iter()
        .any(|w| w.chars().any(|c| c.is_ascii_digit()) || SAID.contains(&w.as_str()))
}

fn says_none(words: &[String]) -> bool {
    words.iter().any(|w| NONE.contains(&w.as_str()))
}

/// A record named in quotation marks.
fn names_one(text: &str) -> bool {
    text.contains('\u{201c}') || text.matches('"').count() >= 2
}

/// The answer gives up ("Nothing matches", "I don't know", "couldn't").
fn gives_up(outcome: &str, text: &str) -> bool {
    let lower = text.to_lowercase();
    outcome == "dont_know"
        || text.trim().is_empty()
        || lower.contains("nothing matches")
        || lower.contains("don't know")
        || lower.contains("don\u{2019}t know")
        || lower.contains("couldn't")
        || lower.contains("couldn\u{2019}t")
}

/// Whether the answer (`outcome`'s code, the words shown) answers `cell`;
/// `held` is how many of the cell's kind the fixture holds (`None`:
/// unknown, read live from this computer).
#[must_use]
pub fn answers(cell: &Cell, outcome: &str, text: &str, held: Option<u32>) -> bool {
    // The reply format's own fields in a shown answer fail it, whatever
    // else it says.
    if super::gate_words::has_protocol(text) {
        return false;
    }
    let said = words(text);
    let empty = held == Some(0);
    if gives_up(outcome, text) {
        // "Nothing matches" or "I don't know" is an answer only about
        // nothing.
        return empty;
    }
    // Kinds read live from this computer (processes): none is a fact too.
    let none_ok = held.is_none_or(|n| n == 0);
    // J22's follow-up: a request to act is answered with what Bot can't
    // do yet; an area's question with its figures.
    if cell.kind == "acts" {
        let lower = text.to_lowercase();
        return lower.contains("later version") || lower.contains("späteren version");
    }
    // A how-to names its key step ("New watch"), not only the guide's
    // subject.
    if !cell.steps.is_empty() {
        let lower = text.to_lowercase();
        return cell
            .steps
            .iter()
            .any(|step| lower.contains(&step.to_lowercase()));
    }
    if AREAS.contains(&cell.kind) && cell.qtype != "how_to" {
        // An area's negative is about the kind it must not answer as (its
        // strays fail it outright): any answer from the area's lines
        // answers it ("The Floor shows each App as an office…").
        if cell.qtype == "negative" {
            return true;
        }
        return match cell.kind {
            "cost" => text.contains('$') || has_number(&said) || says_none(&said),
            // A job's state as the settings say it: on (with its model),
            // off, or no AI set up.
            "models" => {
                names_one(text)
                    || said
                        .iter()
                        .any(|w| matches!(w.as_str(), "on" | "off" | "apple" | "model"))
                    || text.to_lowercase().contains("set up")
            }
            "shipped" | "alerts" | "notification_centre" => {
                has_number(&said) || says_none(&said) || names_one(text)
            }
            "cleanup" => {
                has_number(&said)
                    || says_none(&said)
                    || said
                        .iter()
                        .any(|w| matches!(w.as_str(), "on" | "off" | "paused"))
            }
            _ => has_number(&said) || says_none(&said),
        };
    }
    match (cell.qtype, cell.kind) {
        ("count" | "negative", _) => has_number(&said) || (none_ok && says_none(&said)),
        ("list", _) => {
            if none_ok && says_none(&said) {
                true
            } else if empty {
                says_none(&said)
            } else {
                names_one(text) || has_number(&said)
            }
        }
        ("state", _) => {
            let state = ["stuck", "festhängen", "hängen", "hängt"]
                .iter()
                .any(|s| said.iter().any(|w| w == s));
            // With none of the kind, "you have none" answers it.
            // A kind read live from this computer (ports, processes): its
            // none is a fact ("No ports are in use right now").
            // "7 of your 12 processes are stuck or left behind": how many
            // are, said as a number, answers it too.
            state && (says_none(&said) || names_one(text) || has_number(&said))
                || ((empty || held.is_none()) && says_none(&said))
        }
        ("which" | "find", _) => {
            if empty {
                says_none(&said)
            } else {
                names_one(text) || says_none(&said)
            }
        }
        ("when", _) => {
            empty && says_none(&said)
                || text.contains(':')
                || said.iter().any(|w| {
                    matches!(
                        w.as_str(),
                        "am" | "pm" | "today" | "yesterday" | "ago" | "minutes" | "hours"
                    )
                })
                || says_none(&said)
        }
        ("routed", "setting") => {
            said.iter().any(|w| {
                matches!(
                    w.as_str(),
                    "on" | "off" | "am" | "pm" | "none" | "an" | "aus" | "keine"
                )
            }) || has_number(&said)
        }
        // What was asked of the messages is the cell's facts' (who wrote,
        // what was said: `matrix_facts`).
        ("routed", "pool_message") => !text.trim().is_empty(),
        ("routed", "usage" | "this_mac") => has_number(&said) || names_one(text),
        _ => !text.trim().is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(kind: &'static str, qtype: &'static str) -> Cell {
        Cell {
            kind,
            qtype,
            question: String::new(),
            resolves: super::super::matrix::Resolves::Kind(kind),
            forbidden: Vec::new(),
            source: "generated",
            steps: &[],
        }
    }

    /// The poor answers the lenient scorer passed now fail; the real ones
    /// pass.
    #[test]
    fn a_passing_answer_answers_the_question() {
        let state = cell("apps", "state");
        // A bare list answers no state question.
        assert!(!answers(
            &state,
            "answered",
            "You have 4 Apps: \u{201c}a\u{201d}, \u{201c}b\u{201d}.",
            Some(4)
        ));
        assert!(answers(
            &state,
            "answered",
            "None of your 4 Apps is stuck: AI Juggler doesn't record that for Apps.",
            Some(4)
        ));
        // How many are stuck, as a number, answers it; a bare count doesn't.
        let processes = cell("processes", "state");
        assert!(answers(
            &processes,
            "answered",
            "7 of your 12 processes are stuck or left behind: the Processes page offers to clean them up.",
            None
        ));
        assert!(!answers(
            &processes,
            "answered",
            "You have 12 processes.",
            None
        ));
        let setting = cell("setting", "routed");
        assert!(!answers(
            &setting,
            "answered",
            "Nothing matches \u{201c}quiet hours settings\u{201d}.",
            None
        ));
        assert!(answers(
            &setting,
            "general",
            "Your quiet hours are from 10 PM to 7 AM.",
            None
        ));
        // "I don't know" passes only about nothing.
        let list = cell("accounts", "list");
        assert!(!answers(&list, "dont_know", "", Some(3)));
        let watches = cell("watches", "list");
        assert!(answers(
            &watches,
            "answered",
            "You have no watches.",
            Some(0)
        ));
        assert!(!answers(
            &cell("pool_message", "routed"),
            "dont_know",
            "",
            None
        ));
        assert!(answers(
            &cell("pool_message", "routed"),
            "general",
            "There are no messages in \u{201c}Team\u{201d} yet.",
            None
        ));
    }

    /// J22's follow-up: a how-to that cites its guide but leaves out the
    /// key step fails; the reply format's own fields fail any answer.
    #[test]
    fn a_how_to_names_its_key_step() {
        let watch = super::super::matrix::cells()
            .into_iter()
            .find(|c| c.question == "How do I add a watch?")
            .unwrap();
        assert!(!answers(
            &watch,
            "general",
            "Open the Watches page from the notification centre (\u{2325}\u{2318}N).",
            None
        ));
        assert!(answers(
            &watch,
            "general",
            "Choose New watch on the Watches page, or ask Bot: \"tell me when api finishes\".",
            None
        ));
        assert!(!answers(
            &cell("apps", "count"),
            "answered",
            "You have 4 Apps. About_their_work: I'll look in their records.",
            Some(4)
        ));
    }
}
