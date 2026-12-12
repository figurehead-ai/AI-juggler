//! AJ-E3878 (0.5.9, must-pass row 62): **the reader's language**, read
//! once per report, before any model call, from what the user said and
//! did (never guessed from the report's own words):
//!
//! 1. **A report language the user stated:** a told memory (or a stated
//!    report preference) that speaks of reports and names a language,
//!    „Berichte bitte auf Deutsch“, "Reports in German".
//! 2. **The user card's language:** what the card shows them as told
//!    (their kept notes) naming a language, "I read German best". The
//!    card has no language field of its own; this is where it holds one.
//! 3. **The language they write to Bot in:** their recent questions, each
//!    read as Bot reads a question's language, the most of them winning
//!    (a tie goes to the newest).
//! 4. **The Mac's preferred language:** the system locale's language.
//!
//! Bot writes English and German ([`BotLang`]); a language it doesn't
//! write is English. The result is data for the model ("The reader reads
//! German: write in German, every name as written") and for the check
//! (which English-only rules apply), never a route: every report is
//! still briefed by the model, whatever its language.

use crate::features::bot::dto::BotLang;

/// Where the reader's language was read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    /// A report language the user stated.
    Stated,
    /// The user card's told notes.
    Card,
    /// The language of their questions to Bot.
    Written,
    /// The Mac's preferred language.
    Mac,
    /// Nothing said it: English.
    #[default]
    Default,
}

/// The reader's language and where it was read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reader {
    /// The language.
    pub lang: BotLang,
    /// Where it was read.
    pub source: Source,
}

/// What the reader's language is read from.
#[derive(Clone, Copy, Debug, Default)]
pub struct Read<'a> {
    /// What the user stated for reports (their report preferences' lines,
    /// never a noticed one) and their told notes, newest first.
    pub stated: &'a [String],
    /// The user card's told notes, newest first.
    pub card: &'a [String],
    /// Their questions to Bot, newest first.
    pub written: &'a [String],
    /// The Mac's locale (`de_DE`, `en-US`).
    pub mac: Option<&'a str>,
}

/// The most of their questions read for their language.
pub const WRITTEN_MAX: usize = 10;

/// The line's words, lower case.
fn words(line: &str) -> Vec<String> {
    line.split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// The one language a line names ("German", "Deutsch", "English",
/// "Englisch"); none when it names none, or both.
#[must_use]
pub fn named(line: &str) -> Option<BotLang> {
    let words = words(line);
    let de = words
        .iter()
        .any(|w| matches!(w.as_str(), "german" | "deutsch"));
    let en = words
        .iter()
        .any(|w| matches!(w.as_str(), "english" | "englisch"));
    match (de, en) {
        (true, false) => Some(BotLang::De),
        (false, true) => Some(BotLang::En),
        _ => None,
    }
}

/// The line speaks of how they read, write or want answers ("I read
/// German best", „Antworte mir auf Deutsch“), not of a thing that is
/// German ("the German shop matters most"): a told note sets the
/// language only when it is about language.
fn of_reading(line: &str) -> bool {
    const ABOUT_LANGUAGE: &[&str] = &[
        "read",
        "reads",
        "reading",
        "write",
        "writes",
        "writing",
        "speak",
        "speaks",
        "language",
        "languages",
        "answer",
        "answers",
        "reply",
        "replies",
        "talk",
        "native",
        "lese",
        "lesen",
        "liest",
        "schreib",
        "schreibe",
        "schreiben",
        "sprich",
        "spreche",
        "sprechen",
        "sprache",
        "muttersprache",
        "antworte",
        "antworten",
        "antwort",
    ];
    words(line)
        .iter()
        .any(|w| ABOUT_LANGUAGE.contains(&w.as_str()))
}

/// The line speaks of reports ("report", "reports", "Bericht",
/// "Berichte").
fn of_reports(line: &str) -> bool {
    words(line)
        .iter()
        .any(|w| w.starts_with("report") || w.starts_with("bericht"))
}

/// The language a locale names (`de_DE`: German); none for another.
#[must_use]
pub fn of_locale(locale: &str) -> Option<BotLang> {
    let language = locale
        .split(['_', '-', '.', '@'])
        .next()?
        .trim()
        .to_lowercase();
    match language.as_str() {
        "de" => Some(BotLang::De),
        "en" => Some(BotLang::En),
        _ => None,
    }
}

/// The language most of `written` is in (each read as Bot reads a
/// question's language; a question under three words says neither), a
/// tie going to the newest; none without one to read.
fn of_written(written: &[String]) -> Option<BotLang> {
    let read: Vec<BotLang> = written
        .iter()
        .filter(|q| q.split_whitespace().count() >= 3)
        .take(WRITTEN_MAX)
        .map(|q| crate::features::bot::question::language(q))
        .collect();
    let first = *read.first()?;
    let de = read.iter().filter(|l| **l == BotLang::De).count();
    let en = read.len() - de;
    Some(match de.cmp(&en) {
        std::cmp::Ordering::Greater => BotLang::De,
        std::cmp::Ordering::Less => BotLang::En,
        std::cmp::Ordering::Equal => first,
    })
}

/// The reader's language, in the order above.
#[must_use]
pub fn resolve(read: &Read<'_>) -> Reader {
    let at = |lang: BotLang, source: Source| Reader { lang, source };
    if let Some(lang) = read
        .stated
        .iter()
        .filter(|line| of_reports(line))
        .find_map(|line| named(line))
    {
        return at(lang, Source::Stated);
    }
    if let Some(lang) = read
        .card
        .iter()
        .filter(|line| of_reading(line))
        .find_map(|line| named(line))
    {
        return at(lang, Source::Card);
    }
    if let Some(lang) = of_written(read.written) {
        return at(lang, Source::Written);
    }
    if let Some(lang) = read.mac.and_then(of_locale) {
        return at(lang, Source::Mac);
    }
    Reader::default()
}

/// The reader's language in the app: the report preferences' stated
/// lines (`stated`), the told notes the card shows, the user's recent
/// questions to Bot, the Mac's locale. Read from the store (the user's
/// own words to Bot) and the system's settings; nothing else.
#[must_use]
pub fn of_app(state: &crate::state::AppState, stated: &[String]) -> Reader {
    use crate::features::bot::memory::{NAME_KEY, info_of};
    let mut told: Vec<String> = Vec::new();
    let mut written: Vec<String> = Vec::new();
    if let Ok(storage) = state.storage.lock() {
        if let Ok(records) =
            storage
                .memory()
                .current_of_kind(juggler_core::storage::memory::Kind::Note, None, 12)
        {
            told = records
                .iter()
                .filter(|r| r.subject_key != NAME_KEY)
                .map(|r| info_of(r, 0).text)
                .collect();
        }
        if let Ok(page) = storage.chat().page(None, 30) {
            written = page
                .turns
                .into_iter()
                .filter(|t| !t.redacted && !t.question.trim().is_empty())
                .map(|t| t.question)
                .collect();
        }
    }
    let mut said: Vec<String> = stated.to_vec();
    said.extend(told.iter().cloned());
    let card: Vec<String> = told
        .into_iter()
        .take(crate::features::bot::user_card::TOLD_MAX)
        .collect();
    let mac = crate::features::bot::environment::locale().map(|l| l.id.clone());
    resolve(&Read {
        stated: &said,
        card: &card,
        written: &written,
        mac: mac.as_deref(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    /// The order: stated for reports, then the card, then their questions,
    /// then the Mac.
    #[test]
    fn the_reader_is_read_in_its_order() {
        let stated = lines(&["Berichte bitte auf Deutsch"]);
        let card = lines(&["I read English best"]);
        let written = lines(&["what needs me right now"]);
        let all = Read {
            stated: &stated,
            card: &card,
            written: &written,
            mac: Some("en_US"),
        };
        assert_eq!(
            resolve(&all),
            Reader {
                lang: BotLang::De,
                source: Source::Stated
            }
        );
        let no_stated = Read { stated: &[], ..all };
        assert_eq!(
            resolve(&no_stated),
            Reader {
                lang: BotLang::En,
                source: Source::Card
            }
        );
        let german_questions = lines(&[
            "was braucht mich gerade",
            "wie viel hab ich noch bei fernleaf",
            "what needs me",
        ]);
        let written_only = Read {
            stated: &[],
            card: &[],
            written: &german_questions,
            mac: Some("en_US"),
        };
        assert_eq!(
            resolve(&written_only),
            Reader {
                lang: BotLang::De,
                source: Source::Written
            }
        );
        let mac_only = Read {
            mac: Some("de_DE"),
            ..Read::default()
        };
        assert_eq!(
            resolve(&mac_only),
            Reader {
                lang: BotLang::De,
                source: Source::Mac
            }
        );
        assert_eq!(resolve(&Read::default()), Reader::default());
        // A note about a German thing isn't about language: the card
        // passes it by, and their questions decide.
        let shop = lines(&[
            "the German shop matters most",
            "the German shop is ready for launch",
        ]);
        let english = lines(&["what needs me right now"]);
        assert_eq!(
            resolve(&Read {
                card: &shop,
                written: &english,
                mac: Some("de_DE"),
                ..Read::default()
            }),
            Reader {
                lang: BotLang::En,
                source: Source::Written
            }
        );
        assert_eq!(
            resolve(&Read {
                card: &lines(&["Antworte mir lieber auf Deutsch"]),
                ..Read::default()
            }),
            Reader {
                lang: BotLang::De,
                source: Source::Card
            }
        );
        assert_eq!(
            resolve(&Read {
                mac: Some("fr_FR"),
                ..Read::default()
            }),
            Reader::default(),
            "a language Bot doesn't write is English"
        );
    }

    /// A stated line counts for reports only when it speaks of reports;
    /// a line naming both languages names neither.
    #[test]
    fn a_stated_line_speaks_of_reports_and_names_one_language() {
        let stated = lines(&["Keep the German shop first", "Reports in German"]);
        let read = Read {
            stated: &stated,
            ..Read::default()
        };
        assert_eq!(resolve(&read).source, Source::Stated);
        let other = lines(&["Keep the German shop first"]);
        assert_eq!(
            resolve(&Read {
                stated: &other,
                ..Read::default()
            }),
            Reader::default()
        );
        assert_eq!(named("English or German, either"), None);
        assert_eq!(of_locale("de-AT"), Some(BotLang::De));
    }
}
