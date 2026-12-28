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

/// The note a kept memory quoted for forgetting goes back with, after the
/// sentence quoted (the coordinator's words).
pub const KEPT_NOTE: &str =
    "The user asked you to forget. Call forget with their words; the app then shows the card.";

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
    verb_after_lead(sentence, g, g.forget_verb)
}

/// Whether `sentence` has a first-person lead with one of `verbs` right
/// after it, or ending its clause.
fn verb_after_lead(sentence: &str, g: &Grammar, verbs: &[&str]) -> bool {
    let low = lower(sentence).replace(['\u{2019}', '\u{2018}'], "'");
    let verb = |w: &String| verbs.contains(&w.as_str());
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
    // Bot's own words: a session's question quoted ("…asks: “Should I
    // forget the old fixtures?”") isn't Bot speaking.
    let own = own_words(sentence);
    !negated(&own, g) && forget_after_lead(&own, g)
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

/// `text` with straight quotes paired into curly ones ("…" → “…”), so a
/// quoted question stays one quote when the text is read in sentences
/// (the small model writes straight quotes).
fn curly(text: &str) -> String {
    let mut open = false;
    text.chars()
        .map(|c| match c {
            '"' => {
                open = !open;
                if open { '\u{201c}' } else { '\u{201d}' }
            }
            _ => c,
        })
        .collect()
}

/// `sentence` with what it quotes left out (a lead inside a quote is
/// someone else's: a session asking "Should I delete …?").
fn own_words(sentence: &str) -> String {
    // Each open quote waits for its own close: English “…”, German „…“,
    // straight "…" (the small model writes them).
    let mut closes: Vec<char> = Vec::new();
    let mut out = String::with_capacity(sentence.len());
    for c in sentence.chars() {
        match c {
            _ if closes.last() == Some(&c) => {
                closes.pop();
            }
            '\u{201e}' => closes.push('\u{201c}'),
            '\u{201c}' => closes.push('\u{201d}'),
            '"' => closes.push('"'),
            _ if closes.is_empty() => out.push(c),
            _ => {}
        }
    }
    out
}

/// 0.5.11 (the coordinator's ruling on the p9k replay): whether Bot, in
/// its own words, says it removes ("I'll remove …", "I will delete …"),
/// not negated; read only with a kept memory quoted.
fn says_bot_removes(sentence: &str, g: &Grammar) -> bool {
    let own = own_words(sentence);
    !negated(&own, g) && verb_after_lead(&own, g, g.removal)
}

/// Whether `words` hold one of the memories Bot keeps, `kept`, word for
/// word in its order (two words at least: one word alone is no quote).
fn holds_kept(words: &[String], kept: &[Vec<String>]) -> bool {
    kept.iter()
        .filter(|k| k.len() > 1)
        .any(|k| words.windows(k.len()).any(|w| w == k.as_slice()))
}

/// Whether the forget `sentence` (one that says Bot forgets) quotes a
/// memory Bot keeps as what it would forget: in its clause with forget's
/// verb, or in what that clause points on to (the scope of
/// [`forgets_a_record`]).
fn forgets_a_kept(
    sentence: &str,
    after: &[String],
    kept: &[Vec<String>],
    verbs: &[&str],
    g: &Grammar,
) -> bool {
    let clauses: Vec<Vec<String>> = sentence.split([',', ';', ':']).map(tokens).collect();
    let Some(at) = clauses.iter().position(|t| any_of(t, verbs)) else {
        return false;
    };
    let points_on = sentence.trim_end().ends_with(':') || any_of(&clauses[at], g.pointer);
    let rest: Vec<String> = clauses[at + 1..]
        .iter()
        .flatten()
        .chain(after)
        .cloned()
        .collect();
    holds_kept(&clauses[at], kept) || (points_on && holds_kept(&rest, kept))
}

/// Each read sentence with the words of the sentences after it (what a
/// pointer such as "the following:" points on to).
fn with_after(reads: &[reader::Read]) -> impl Iterator<Item = (&reader::Read, Vec<String>)> {
    reads.iter().enumerate().map(|(at, r)| {
        let after = reads[at + 1..]
            .iter()
            .flat_map(|n| tokens(&n.shown))
            .collect();
        (r, after)
    })
}

/// 0.5.11 (the coordinator's ruling on p8k and p9k: "I can forget the
/// following:" and the memory list copied, no `forget` call): the draft's
/// sentences that say Bot forgets and quote a memory it keeps (`kept`, by
/// their exact words) as what it would forget, as faults. Only for a turn
/// with no card and no `forget` call; "I can forget anything you told me"
/// quotes none, and a list of memories that doesn't say Bot forgets
/// ("what do you remember?") is left alone.
#[must_use]
pub fn quotes_kept(text: &str, lang: BotLang, kept: &[String]) -> Vec<Fault> {
    let kept: Vec<Vec<String>> = kept.iter().map(|k| tokens(k)).collect();
    let grammars = grammar::both(lang);
    let reads = reader::read(&curly(text), lang);
    let mut faults = Vec::new();
    for (r, after) in with_after(&reads) {
        if grammars.iter().any(|g| {
            (says_bot_forgets(&r.shown, g)
                && forgets_a_kept(&r.shown, &after, &kept, g.forget_verb, g))
                || (says_bot_removes(&r.shown, g)
                    && forgets_a_kept(&r.shown, &after, &kept, g.removal, g))
        }) {
            faults.push(Fault::new(
                Class::KeptQuoted,
                r,
                "a kept memory quoted, forget not called".to_owned(),
            ));
        }
    }
    faults
}

/// Why `sentence`, in a draft that says Bot forgets, promises a card or
/// a forget, else `None`.
fn promise_in(sentence: &str, g: &Grammar) -> Option<&'static str> {
    let own = own_words(sentence);
    let sentence = own.as_str();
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
    let reads = reader::read(&curly(text), lang);
    let opened = reads
        .iter()
        .any(|r| grammars.iter().any(|g| says_bot_forgets(&r.shown, g)));
    if !opened {
        return Vec::new();
    }
    let mut faults = Vec::new();
    for (r, after) in with_after(&reads) {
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
