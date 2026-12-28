//! 0.5.11 (the coordinator's ruling after the three real runs: "forget my
//! name" got "I will forget your name. The app will show you a card to
//! confirm." with no `forget` call and no card): **a card promised that
//! isn't there.**
//!
//! The check is on only when the draft itself says Bot forgets: a sentence
//! with the first person and forget's own verb, not negated ("I will
//! forget your name", "I can forget the following", "Ich werde deinen
//! Namen vergessen"). In such a draft these are promises: that sentence
//! with the future; a sentence with the card and the future, or the card
//! and confirming (present tense too: "zeigt dir eine Karte, um dies zu
//! bestätigen"); a question asking to confirm. In every other draft,
//! nothing ("This will delete the pool" or "The Accounts card will show
//! how much room is left" answer other questions). Negated is no promise
//! ("I will not forget that"). It judges only what Bot claims of its own
//! act this turn, never the user's words, and never picks a tool. The
//! words are the grammar's ([`grammar::Grammar::forget_verb`], `card`,
//! `confirm`, `future`, `will`, `able`, `i`, `negation`, `pointer`,
//! `memory_word`).
//!
//! The coordinator's ruling on the short rerun (w3's "forget that": "I can
//! forget the following: - “Work” (Claude) account, its 2 sessions … This
//! action deletes the sessions …"): in such a draft, a record that isn't
//! a memory (an account, a session, a project: [`kinds`]) named as what
//! would be forgotten is a fault too. "I can forget anything you told me"
//! names none. A turn that shows the forget card never gets here: it ends
//! on the card's own question (`Run::card_turn`).

use super::grammar::{self, Grammar};
use super::reader;
use super::text::{find_form, has_form, lower};
use super::{Class, Fault};
use crate::features::ai::kinds;
use crate::features::bot::dto::BotLang;

/// The note a promised card goes back with, after the sentence quoted.
pub const UNSHOWN_NOTE: &str = "No card was shown: forget wasn't called this turn. Call it with the user's words, or say you didn't find one.";

/// The note a record offered for forgetting goes back with, after the
/// sentence quoted (the coordinator's words).
pub const NOT_MEMORY_NOTE: &str = "forget is only for what the user told you. Call it with their words, or say you didn't find one.";

/// Whole words, lower case: a hyphen or an apostrophe stays inside one
/// ("card-sorting" is one word, never "card").
fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(['\u{2019}', '\u{2018}'], "'")
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-')
        .map(|w| w.trim_matches(['\'', '-']).to_owned())
        .filter(|w| !w.is_empty())
        .collect()
}

fn any_of(toks: &[String], class: &[&str]) -> bool {
    toks.iter().any(|t| class.contains(&t.as_str()))
}

fn negated(sentence: &str, g: &Grammar) -> bool {
    has_form(sentence, g.negation)
}

/// Whether `sentence` has a first-person lead ("I", "I will", "I can",
/// "ich werde") with forget's own verb right after it, or ending its
/// clause (German puts the verb last: "Ich werde deinen Namen vergessen").
fn forget_after_lead(sentence: &str, g: &Grammar) -> bool {
    let low = lower(sentence).replace(['\u{2019}', '\u{2018}'], "'");
    let verb = |w: &String| g.forget_verb.contains(&w.as_str());
    g.will.iter().chain(g.able).chain(g.i).any(|lead| {
        find_form(&low, lead).into_iter().any(|at| {
            let rest = &low[at + lead.len()..];
            let clause = rest
                .split([',', ';', ':', '.', '!', '?'])
                .next()
                .unwrap_or_default();
            let after = tokens(clause);
            after.first().is_some_and(verb) || (after.len() > 1 && after.last().is_some_and(verb))
        })
    })
}

/// Whether `sentence` says Bot forgets: forget's own verb right after a
/// first-person lead, not negated.
fn says_bot_forgets(sentence: &str, g: &Grammar) -> bool {
    !negated(sentence, g) && forget_after_lead(sentence, g)
}

/// Whether `words` name a record that isn't a memory ([`kinds`]) and no
/// memory ("your note about the api project" is a memory).
fn names_a_record(words: &[String], g: &Grammar) -> bool {
    !kinds::named(words).is_empty() && !any_of(words, g.memory_word)
}

/// Whether the forget `sentence` (one that says Bot forgets) names a
/// record as what it would forget: in its clause with forget's verb, or,
/// when that clause points on ("the following:", "folgendes"), in what
/// comes after it (`after`).
fn forgets_a_record(sentence: &str, after: &[String], g: &Grammar) -> bool {
    let clauses: Vec<Vec<String>> = sentence.split([',', ';', ':']).map(tokens).collect();
    let Some(at) = clauses.iter().position(|t| any_of(t, g.forget_verb)) else {
        return false;
    };
    let points_on = sentence.trim_end().ends_with(':') || any_of(&clauses[at], g.pointer);
    // What it points on to: the rest of its sentence ("folgendes
    // vergessen: das Konto …"), then the sentences after it.
    let rest: Vec<String> = clauses[at + 1..]
        .iter()
        .flatten()
        .chain(after)
        .cloned()
        .collect();
    names_a_record(&clauses[at], g) || (points_on && names_a_record(&rest, g))
}

/// Why `sentence`, in a draft that says Bot forgets, promises a card or
/// a forget, else `None`.
fn promise_in(sentence: &str, g: &Grammar) -> Option<&'static str> {
    if negated(sentence, g) {
        return None;
    }
    let toks = tokens(sentence);
    let low = lower(sentence).replace(['\u{2019}', '\u{2018}'], "'");
    let future = g.future.iter().any(|f| !find_form(&low, f).is_empty());
    let card = any_of(&toks, g.card);
    let confirm = any_of(&toks, g.confirm);
    if has_form(sentence, g.will) && any_of(&toks, g.forget_verb) {
        return Some("Bot says it will forget");
    }
    if card && (future || confirm) {
        return Some("a card is said to show");
    }
    if confirm && sentence.trim_end().ends_with('?') {
        return Some("the user is asked to confirm");
    }
    None
}

/// The draft's sentences, on a turn without a card, that promise a card
/// or a forget, or offer a record that isn't a memory for forgetting, as
/// faults; none unless the draft says Bot forgets.
#[must_use]
pub fn unshown(text: &str, lang: BotLang) -> Vec<Fault> {
    let grammars = grammar::both(lang);
    let reads = reader::read(text, lang);
    let opened = reads
        .iter()
        .any(|r| grammars.iter().any(|g| says_bot_forgets(&r.shown, g)));
    if !opened {
        return Vec::new();
    }
    let mut faults = Vec::new();
    for (at, r) in reads.iter().enumerate() {
        let after: Vec<String> = reads[at + 1..]
            .iter()
            .flat_map(|n| tokens(&n.shown))
            .collect();
        let record = grammars
            .iter()
            .any(|g| says_bot_forgets(&r.shown, g) && forgets_a_record(&r.shown, &after, g));
        if record {
            faults.push(Fault::new(
                Class::NotMemory,
                r,
                "a record, not a memory".to_owned(),
            ));
        } else if let Some(why) = grammars.iter().find_map(|g| promise_in(&r.shown, g)) {
            faults.push(Fault::new(Class::Unshown, r, why.to_owned()));
        }
    }
    faults
}

#[cfg(test)]
#[path = "card_tests.rs"]
mod tests;
