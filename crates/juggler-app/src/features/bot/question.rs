//! A question's typed filter and its words (ADR-0034 §6.6): the
//! [`Reading`] the record tools fill from the model's typed arguments
//! (states, kinds, a time, the words naming a subject), a text's words,
//! its language and the user's own words after a post's quote.
//!
//! 0.5.11 (no keyword routing): nothing here reads what a question asks
//! from its words. The free-text reader ⌘K's Search needs lives in
//! Search's own private module, where Bot's loop can't reach it.

use super::dto::{BotLang, BotState, BotUnknown};
use crate::features::ai::kinds::Kind;

/// What a question asks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// Its language.
    pub lang: BotLang,
    /// The states it asks about (empty: any).
    pub states: Vec<BotState>,
    /// The kinds of record it asks about.
    pub kinds: Kinds,
    /// The time it asks about.
    pub when: When,
    /// The words that name its subject, lower case.
    pub subject: Vec<String>,
    /// Something AI Juggler doesn't record.
    pub unknown: Option<BotUnknown>,
    /// Asks for the most room first ("which account has the most room").
    pub most_room: bool,
    /// 0.5.2 G18: it asks what needs the user ("what needs me"): a
    /// session by Home's Needs you (a failure included), a task by the
    /// states it waits in.
    pub needs: bool,
    /// AJ-E3829: an Accounts question about usage, answered by code from
    /// the Account rows ([`super::usage`]).
    pub usage: Option<Usage>,
    /// 0.5.5 J16: it asks how many ("how many accounts are there in
    /// total?"): the number is code's, from every match
    /// ([`super::count`]), never the model's.
    pub count: bool,
    /// 0.5.5 J21 (J22 §3.2): the kinds it names, by the one kind
    /// registry, in the order named (empty: none, the look-up's reach).
    pub asked: Vec<Kind>,
}

/// AJ-E3829: what an Accounts question asks about their usage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    /// Out of usage, at or over a limit.
    Out,
    /// Near a limit.
    Near,
    /// When a window resets: the window named (`five_hour`, `weekly`), or
    /// any.
    Resets(Option<&'static str>),
    /// Which Account has the most room.
    MostRoom,
    /// 0.5.7 (the coordinator's control run: "How much usage is left on
    /// Work Max?" read every Account): how much one Account (or each) has
    /// left, its fullest window, fullest first.
    Left,
}

/// The kinds of record named.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each says whether the question names one kind of record"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kinds {
    /// Sessions (agents).
    pub sessions: bool,
    /// Tasks.
    pub tasks: bool,
    /// Accounts, usage and runway.
    pub accounts: bool,
    /// 0.5.5 J21: pools, their own kind (their tasks with them).
    pub pools: bool,
}

impl Kinds {
    /// None named: every kind but Accounts (the "every session, task and
    /// pool" reach).
    #[must_use]
    pub const fn any(self) -> bool {
        self.sessions || self.tasks || self.accounts || self.pools
    }
}

/// The time a question names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum When {
    /// None.
    #[default]
    Any,
    /// Today (and "this morning").
    Today,
    /// Yesterday.
    Yesterday,
    /// This week.
    ThisWeek,
}

/// A text's words, lower case.
pub(super) fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        let c = if c == '’' { '\'' } else { c };
        if c.is_alphanumeric()
            || (c == '\'' && !current.is_empty())
            || ((c == '-' || c == '_' || c == '.') && !current.is_empty())
        {
            current.extend(c.to_lowercase());
        } else if !current.is_empty() {
            out.push(
                std::mem::take(&mut current)
                    .trim_end_matches(['\'', '-', '.', '_'])
                    .to_owned(),
            );
        }
    }
    if !current.is_empty() {
        out.push(current.trim_end_matches(['\'', '-', '.', '_']).to_owned());
    }
    out.retain(|t| !t.is_empty());
    out
}

pub(crate) const GERMAN: &[&str] = &[
    // J22's follow-up: "Wie viele belegte ports gibt es?", "Wie kann ich
    // eine Erinnerung setzen?" read as English with only "wie" known.
    "viele",
    "wieviele",
    "gibt",
    "es",
    "zeige",
    "zeig",
    "meine",
    "meinen",
    "mein",
    "kann",
    "ich",
    "eine",
    "einen",
    "setzen",
    "alle",
    // A German reply's own words (`general::in_german` reads them too).
    "du",
    "hast",
    "deine",
    "dein",
    "keine",
    "kein",
    "für",
    "auf",
    "mit",
    "von",
    "dann",
    "oder",
    "wähle",
    "wird",
    "werden",
    "was",
    "welche",
    "welcher",
    "welches",
    "wie",
    "wer",
    "wann",
    "wo",
    "ist",
    "sind",
    "hat",
    "haben",
    "gerade",
    "heute",
    "gestern",
    "fertig",
    "hängt",
    "hängen",
    "sitzung",
    "sitzungen",
    "aufgabe",
    "aufgaben",
    "mich",
    "mir",
    "noch",
    "läuft",
    "laufen",
    "konto",
    "konten",
    "braucht",
    "wartet",
    "fest",
    "festgefahren",
    "blockiert",
    "dass",
    "merk",
    "merke",
    "nicht",
    "und",
    "der",
    "die",
    "das",
    "den",
    "dem",
    "fehlgeschlagen",
    "diese",
    "woche",
];

/// The question's language, from its words (German when two or more of
/// its words are German's own).
#[must_use]
pub fn language(text: &str) -> BotLang {
    let words = tokens(text);
    let german = words
        .iter()
        .filter(|w| GERMAN.contains(&w.as_str()) && !matches!(w.as_str(), "was" | "die"))
        .count()
        + usize::from(
            text.chars()
                .any(|c| matches!(c, 'ä' | 'ö' | 'ü' | 'ß' | 'Ä' | 'Ö' | 'Ü')),
        );
    if german >= 2 || (german >= 1 && words.len() <= 3) {
        BotLang::De
    } else {
        BotLang::En
    }
}

/// Words that say nothing of the subject (the harness's `STOP`, trimmed
/// to Bot's records).
pub(super) const STOP: &[&str] = &[
    "happen",
    "happened",
    "happens",
    "happening",
    "change",
    "changed",
    "changes",
    "went",
    "go",
    "goes",
    "doing",
    "make",
    "made",
    "how",
    "what",
    "what's",
    "whats",
    "which",
    "when",
    "where",
    "who",
    "why",
    "did",
    "does",
    "do",
    "done",
    "is",
    "are",
    "was",
    "were",
    "be",
    "been",
    "being",
    "has",
    "have",
    "had",
    "the",
    "a",
    "an",
    "in",
    "on",
    "of",
    "for",
    "to",
    "at",
    "by",
    "with",
    "from",
    "into",
    "it",
    "its",
    "it's",
    "this",
    "that",
    "these",
    "those",
    "my",
    "me",
    "i",
    "we",
    "our",
    "us",
    "you",
    "your",
    "take",
    "took",
    "now",
    "right",
    "please",
    "tell",
    "show",
    "can",
    "could",
    "would",
    "will",
    "much",
    "many",
    "any",
    "all",
    "so",
    "far",
    "just",
    "also",
    "still",
    "again",
    "about",
    "as",
    "and",
    "or",
    "but",
    "not",
    "no",
    "yes",
    "there",
    "here",
    "anything",
    "else",
    "something",
    "everything",
    "list",
    // The capability matrix's run (2026-12-03): "Find the session called
    // web." looked for "find called web", "Zeige meine pools." for "zeige
    // meine".
    "find",
    "called",
    "named",
    "zeige",
    "zeig",
    "meine",
    "mein",
    "liste",
    "finde",
    "give",
    "get",
    "got",
    "let",
    "know",
    "see",
    "look",
    "looks",
    "need",
    "needs",
    "me?",
    "up",
    // AJ-E3829: "which accounts are out of usage" named no Account "out".
    "out",
    "their",
    "they",
    "them",
    "one",
    "ones",
    "some",
    "who's",
    "most",
    "least",
    "more",
    "less",
    "left",
    "used",
    "use",
    "using",
    "currently",
    "current",
    "latest",
    "recent",
    "recently",
    "time",
    "times",
    "today",
    "yesterday",
    "week",
    "morning",
    "this",
    "since",
    "last",
    "did",
    "i've",
    "id",
    "wie",
    "was",
    "welche",
    "welcher",
    "welches",
    "welchen",
    "welchem",
    "wann",
    "wo",
    "wer",
    "hat",
    "haben",
    "hatte",
    "ist",
    "sind",
    "war",
    "waren",
    "wurde",
    "wurden",
    "werden",
    "wird",
    "der",
    "die",
    "das",
    "den",
    "dem",
    "des",
    "ein",
    "eine",
    "einen",
    "einem",
    "einer",
    "im",
    "in",
    "am",
    "an",
    "auf",
    "von",
    "für",
    "mit",
    "bei",
    "zu",
    "zum",
    "zur",
    "es",
    "mir",
    "mich",
    "ich",
    "du",
    "dir",
    "uns",
    "hier",
    "da",
    "noch",
    "jetzt",
    "heute",
    "gestern",
    "gerade",
    "bitte",
    "mal",
    "und",
    "oder",
    "aber",
    "nicht",
    "kein",
    "keine",
    "woche",
    "diese",
    "dieser",
    "dieses",
    "alle",
    "etwas",
    "sonst",
    "gibt",
];

/// 0.5.2 G59: the user's own words after the feed's "About this post:
/// “…”" (Ask Bot on a post starts the question with the post's sentence;
/// the post's record rides on the chip, by its key). The sentence's
/// closing quote is found by its pairs, a session's quoted name inside it
/// included. The whole text when it doesn't start so, or nothing follows.
#[must_use]
pub fn after_post(text: &str) -> &str {
    let Some(rest) = text.trim_start().strip_prefix("About this post:") else {
        return text;
    };
    let rest = rest.trim_start();
    if !rest.starts_with('\u{201c}') {
        return text;
    }
    let mut depth = 0_u32;
    for (at, c) in rest.char_indices() {
        match c {
            '\u{201c}' => depth += 1,
            '\u{201d}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let own = rest[at + c.len_utf8()..].trim();
                    return if own.is_empty() { text } else { own };
                }
            }
            _ => {}
        }
    }
    text
}

/// 0.5.11 (no keyword routing): a text's words that may name a record:
/// its words without the language's joining words, one-letter words and
/// bare numbers. No cue is read from them: what they name is the
/// records' data ([`super::lookup::named_words`]).
#[must_use]
pub(crate) fn content_words(text: &str) -> Vec<String> {
    tokens(text)
        .into_iter()
        .filter(|w| {
            !STOP.contains(&w.as_str())
                && w.chars().count() > 1
                && !w.chars().all(|c| c.is_ascii_digit())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.5.2 G59: Ask Bot on a post asks the user's own words; the post's
    /// sentence (its quoted names too) isn't read as the question.
    #[test]
    fn a_post_s_sentence_is_not_the_question() {
        let asked = "About this post: \u{201c}\u{201c}Fix the login\u{201d} finished in shop, in under a minute.\u{201d} did it finish cleanly?";
        assert_eq!(after_post(asked), "did it finish cleanly?");
        let bare = "About this post: \u{201c}Fix the login finished.\u{201d} ";
        assert_eq!(after_post(bare), bare, "nothing asked after it");
        assert_eq!(after_post("what is 3+5"), "what is 3+5");
        assert_eq!(
            after_post("About this post: no quote here"),
            "About this post: no quote here"
        );
        assert_eq!(language("Welche Sitzungen sind heute fertig?"), BotLang::De);
    }
}
