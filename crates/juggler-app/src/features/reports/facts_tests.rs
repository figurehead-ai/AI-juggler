#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::Facts;
use crate::features::bot::dto::BotLang;
use crate::features::reports::morning;

fn maya() -> Facts {
    Facts::of_seed(&morning::maya().seed)
}

/// The maintainer's 0.5.9 filler, word for word but for the names, tells
/// nothing and is refused; so is a hedge over a session's name.
#[test]
fn a_sentence_that_only_says_it_moves_tells_no_fact() {
    let facts = maya();
    for filler in [
        "\u{201c}invoice-app\u{201d} is moving, and the fact that it is described as moving shows it is progressing.",
        "\u{201c}landing-site\u{201d} is moving, as it stands with no measured progress showing any finish, closure, or movement.",
        "\u{201c}recurring-invoices\u{201d} keeps working steadily on \u{201c}invoice-app\u{201d}.",
        "Work on \u{201c}cli-tools\u{201d} is underway and active.",
    ] {
        assert!(!facts.says(filler, &[], BotLang::En), "{filler}");
    }
}

/// A sentence holds a fact from the records, the agent's own words, its
/// note or the project's docs; or a number (held to the records by the
/// report's count checks).
#[test]
fn a_sentence_that_tells_what_the_records_hold_passes() {
    let facts = maya();
    for fact in [
        // Its agent's last words.
        "\u{201c}recurring-invoices\u{201d} set recurring invoices to go out on the 1st of each month.",
        // Its note, as theirs.
        "Its agent says the reminder emails are left.",
        // The docs: what the project is for.
        "\u{201c}landing-site\u{201d} is the marketing site with pricing and sign-up.",
        // An outcome word its record holds.
        "\u{201c}pricing-copy\u{201d} ended its turns in \u{201c}landing-site\u{201d}.",
        // A number.
        "\u{201c}csv-export\u{201d} ended 1 turn.",
    ] {
        assert!(facts.says(fact, &[], BotLang::En), "{fact}");
    }
}

/// A sentence is held to the records it cites: another project's docs are
/// no fact for it.
#[test]
fn a_fact_is_its_cited_records() {
    let day = morning::maya();
    let facts = Facts::of_seed(&day.seed);
    let pricing = day
        .seed
        .rows
        .iter()
        .find(|r| r.id == "maya-pricing")
        .unwrap()
        .clone();
    let text = "\u{201c}landing-site\u{201d} sends invoices to freelancers.";
    assert!(!facts.says(text, std::slice::from_ref(&pricing), BotLang::En));
    assert!(facts.says(
        "\u{201c}landing-site\u{201d} holds the pricing and the FAQ.",
        &[pricing],
        BotLang::En
    ));
}

/// Another reader: a sentence that names its session as written, or
/// shares a word of the facts, holds (the facts are mostly English).
#[test]
fn another_language_holds_by_names_and_shared_words() {
    let facts = maya();
    assert!(facts.says(
        "\u{201e}recurring-invoices\u{201c} hat die Arbeit an \u{201e}invoice-app\u{201c} fortgesetzt.",
        &[],
        BotLang::De
    ));
    assert!(!facts.says(
        "\u{201e}invoice-app\u{201c} kommt voran, was zeigt, dass es Fortschritt gibt.",
        &[],
        BotLang::De
    ));
}

/// Code's lines on the gate's days tell their facts by construction: the
/// rule never drops one.
#[test]
fn code_lines_always_tell_a_fact() {
    use crate::features::reports::check::Sentence;
    for day in [morning::maya(), morning::night()] {
        let facts = Facts::of_seed(&day.seed);
        let news = crate::features::reports::single::records(&day.seed);
        let zone = jiff::tz::TimeZone::UTC;
        for line in crate::features::reports::single::lines(&day.seed, &news, &zone) {
            let s = Sentence {
                text: line.text.clone(),
                rows: crate::features::reports::single::rows_of(&line.cites, &news),
            };
            assert!(facts.says(&s.text, &s.rows, BotLang::En), "{}", s.text);
        }
    }
}

/// A note told of an agent that gave none is a false fact, not a fact.
#[test]
fn a_note_no_agent_gave_is_no_fact() {
    let day = morning::maya();
    let facts = Facts::of_seed(&day.seed);
    let pricing: Vec<_> = day
        .seed
        .rows
        .iter()
        .filter(|r| r.id == "maya-pricing")
        .cloned()
        .collect();
    assert!(!facts.says(
        "The agent's note says \u{201c}pricing-copy\u{201d} ended its turns.",
        &pricing,
        BotLang::En
    ));
    let recurring: Vec<_> = day
        .seed
        .rows
        .iter()
        .filter(|r| r.id == "maya-recurring")
        .cloned()
        .collect();
    assert!(facts.says(
        "Its agent's note says the reminder emails are left.",
        &recurring,
        BotLang::En
    ));
}
