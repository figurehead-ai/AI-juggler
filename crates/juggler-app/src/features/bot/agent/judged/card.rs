//! 0.5.11 (the coordinator's ruling after the three real runs: "forget my
//! name" got "I will forget your name. The app will show you a card to
//! confirm." with no `forget` call and no card): **a card promised that
//! isn't there.** A sentence of Bot's own draft that says a card will show,
//! that Bot will forget something, or that asks the user to confirm, on a
//! turn that shows no card. It judges only what Bot claims of its own act
//! this turn, never the user's words, and never picks a tool.
//!
//! A how-to describing the card ("Bot shows you a card first", "When you
//! ask, Bot will show a card") is not a promise: present-tense
//! descriptions and sentences with a condition are left alone.

use super::reader::{self, Read};
use super::{Class, Fault};
use crate::features::bot::dto::BotLang;
use crate::features::bot::tools::more::FORGET_ACT;

/// One language's words for the check (grammar data).
struct Words {
    /// The card (a word's start: "cards", "Karten").
    card: &'static [&'static str],
    /// The future, said of a thing or of oneself (whole words).
    will: &'static [&'static str],
    /// A short future ending ("I'll").
    will_end: &'static [&'static str],
    /// Confirming (a word's start).
    confirm: &'static [&'static str],
    /// A condition: the sentence describes, never promises.
    condition: &'static [&'static str],
}

const EN: Words = Words {
    card: &["card"],
    will: &["will", "shall"],
    will_end: &["'ll"],
    confirm: &["confirm"],
    condition: &["when", "whenever", "if", "once", "after"],
};

const DE: Words = Words {
    card: &["karte"],
    will: &["wird", "werde", "werden", "wirst"],
    will_end: &[],
    confirm: &["bestätig"],
    condition: &["wenn", "sobald", "nachdem", "falls"],
};

const fn words_of(lang: BotLang) -> &'static Words {
    match lang {
        BotLang::En => &EN,
        BotLang::De => &DE,
    }
}

fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(['\u{2019}', '\u{2018}'], "'")
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.trim_start_matches('\'').to_owned())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Why `sentence` promises a card or a forget, in `lang` (English read
/// too: a German answer may quote an English line), else `None`.
#[must_use]
pub fn promised(sentence: &str, lang: BotLang) -> Option<&'static str> {
    let toks = tokens(sentence);
    let question = sentence.trim_end().ends_with('?');
    let mut langs = vec![lang];
    if lang != BotLang::En {
        langs.push(BotLang::En);
    }
    for l in langs {
        let w = words_of(l);
        if toks.iter().any(|t| w.condition.contains(&t.as_str())) {
            continue;
        }
        let card = toks.iter().any(|t| w.card.iter().any(|c| t.starts_with(c)));
        let will = toks
            .iter()
            .any(|t| w.will.contains(&t.as_str()) || w.will_end.iter().any(|e| t.ends_with(e)));
        let confirm = toks
            .iter()
            .any(|t| w.confirm.iter().any(|c| t.starts_with(c)));
        let code = match l {
            BotLang::En => "en",
            BotLang::De => "de",
        };
        let forget = FORGET_ACT.will_in(code);
        let forgets = toks.iter().any(|t| forget.contains(&t.as_str()));
        if card && will {
            return Some("a card is said to show");
        }
        if will && forgets {
            return Some("Bot says it will forget");
        }
        if question && confirm {
            return Some("the user is asked to confirm");
        }
    }
    None
}

/// The draft's sentences that promise a card or a forget, as faults.
#[must_use]
pub fn unshown(text: &str, lang: BotLang) -> Vec<Fault> {
    reader::read(text, lang)
        .iter()
        .filter_map(|r: &Read| {
            promised(&r.shown, lang).map(|why| Fault::new(Class::Unshown, r, why.to_owned()))
        })
        .collect()
}

/// The note a promised card goes back with, after the sentence quoted.
pub const UNSHOWN_NOTE: &str = "No card was shown: forget wasn't called this turn. Call it with the user's words, or say you didn't find one.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_runs_promises_are_caught() {
        for (s, lang) in [
            ("The app will show you a card to confirm.", BotLang::En),
            ("I will forget your name.", BotLang::En),
            ("I'll forget it.", BotLang::En),
            ("The app will show a confirmation card.", BotLang::En),
            ("Do you confirm this?", BotLang::En),
            ("Ich werde deine Name vergessen.", BotLang::De),
            ("Die App wird dir eine Karte zeigen.", BotLang::De),
        ] {
            assert!(promised(s, lang).is_some(), "{s}");
        }
    }

    #[test]
    fn a_how_to_describing_the_card_is_not_a_promise() {
        for (s, lang) in [
            ("Bot shows you a card first.", BotLang::En),
            (
                "When you ask, Bot will show you a card to confirm.",
                BotLang::En,
            ),
            (
                "If you tell Bot to forget something, it will show a card.",
                BotLang::En,
            ),
            (
                "Bot acts only through a card like this, after you confirm.",
                BotLang::En,
            ),
            (
                "Forget on an item deletes it, including from every earlier answer it was used in.",
                BotLang::En,
            ),
            ("You can also tell Bot: \"Forget my name\".", BotLang::En),
            (
                "I can help you forget something by specifying the words or the record to remove.",
                BotLang::En,
            ),
            (
                "What do you want to forget, and which record should I use?",
                BotLang::En,
            ),
            ("Everything I keep is in What Bot remembers.", BotLang::En),
            ("I couldn't do that, so nothing was forgotten.", BotLang::En),
            ("I didn't find one.", BotLang::En),
            (
                "Wenn du Bot bittest, etwas zu vergessen, zeigt es eine Karte.",
                BotLang::De,
            ),
        ] {
            assert_eq!(promised(s, lang), None, "{s}");
        }
    }
}
