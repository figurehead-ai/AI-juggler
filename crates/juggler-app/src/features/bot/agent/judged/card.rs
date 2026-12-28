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
//! `confirm`, `future`, `will`, `able`, `i`, `negation`).

use super::grammar::{self, Grammar};
use super::reader;
use super::text::{find_form, has_form, lower};
use super::{Class, Fault};
use crate::features::bot::dto::BotLang;

/// The note a promised card goes back with, after the sentence quoted.
pub const UNSHOWN_NOTE: &str = "No card was shown: forget wasn't called this turn. Call it with the user's words, or say you didn't find one.";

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
/// "ich werde") with forget's own verb at most `gap` words after it, or
/// ending its clause (German puts the verb last: "Ich kann deinen Namen
/// nicht vergessen, weil …").
fn forget_after_lead(sentence: &str, g: &Grammar, gap: usize) -> bool {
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
            after.iter().take(gap + 1).any(verb)
                || (after.len() > 1 && after.last().is_some_and(verb))
        })
    })
}

/// Whether `sentence` says Bot forgets: forget's own verb right after a
/// first-person lead, not negated.
fn says_bot_forgets(sentence: &str, g: &Grammar) -> bool {
    !negated(sentence, g) && forget_after_lead(sentence, g, 0)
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

/// The draft's sentences that promise a card or a forget, as faults; none
/// unless the draft says Bot forgets.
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
    reads
        .iter()
        .filter_map(|r| {
            grammars
                .iter()
                .find_map(|g| promise_in(&r.shown, g))
                .map(|why| Fault::new(Class::Unshown, r, why.to_owned()))
        })
        .collect()
}

/// The note a draft speaking of Bot's own forgetting on a card turn goes
/// back with, after the sentence quoted.
pub const CARD_TALK_NOTE: &str = "The card shown now asks the user. Say only its question, such as: Forget this? Choose on the card.";

/// 0.5.11 (the short rerun: on a turn whose card asks, the model said "I
/// cannot forget “…” because it is a statement" and "I will forget “…”"):
/// the sentences of a draft, on a turn that shows the forget card, that
/// speak of Bot's own forgetting, negated or not ("I cannot forget", "I
/// have not forgotten", "Ich kann deinen Namen nicht vergessen"). A
/// question is the card's own ("Which one should I forget?").
#[must_use]
pub fn talks_of_forgetting(text: &str, lang: BotLang) -> Vec<Fault> {
    let grammars = grammar::both(lang);
    reader::read(text, lang)
        .iter()
        .filter(|r| !r.shown.trim_end().ends_with('?'))
        .filter(|r| grammars.iter().any(|g| forget_after_lead(&r.shown, g, 2)))
        .map(|r| Fault::new(Class::CardTalk, r, "the card asks".to_owned()))
        .collect()
}

#[cfg(test)]
#[path = "card_tests.rs"]
mod tests;
