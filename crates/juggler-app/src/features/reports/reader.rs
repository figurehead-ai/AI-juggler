//! AJ-E3878 (0.5.9, must-pass row 62): **the reader's language**, read
//! once per report, before any model call, from what the user said and
//! did (never guessed from the report's own words, never from word
//! lists):
//!
//! 1. **The language they asked for:** the `lang:user` key
//!    ([`crate::features::bot::memory::LANG_KEY`]), a BCP-47 tag the model
//!    filled in `remember`'s structured `reply_language` when they said
//!    which language Bot should answer and write in („Antworte mir bitte
//!    auf Deutsch“, "please stick to German"). The model reads what they
//!    meant; code reads only the tag.
//! 2. **The language they write to Bot in:** their recent questions, each
//!    read as Bot reads a question's language, the most of them winning
//!    (a tie goes to the newest).
//! 3. **The Mac's preferred language:** the system locale's language.
//!
//! Bot writes English and German ([`BotLang`]); a language it doesn't
//! write is English (a kept tag for another language too). The result is
//! data for the model ("The reader reads German: write in German, every
//! name as written") and for the check (which English-only rules apply),
//! never a route: every report is still briefed by the model, whatever
//! its language.

use crate::features::bot::dto::BotLang;

/// Where the reader's language was read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    /// The language they asked for (the `lang:user` key).
    Key,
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
    /// The `lang:user` key's tag (`de`, `en-US`), when they asked.
    pub key: Option<&'a str>,
    /// Their questions to Bot, newest first.
    pub written: &'a [String],
    /// The Mac's locale (`de_DE`, `en-US`).
    pub mac: Option<&'a str>,
}

/// The most of their questions read for their language.
pub const WRITTEN_MAX: usize = 10;

/// The language a locale or a language tag names (`de_DE`, `de-AT`:
/// German); none for another.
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
    if let Some(tag) = read.key.map(str::trim).filter(|t| !t.is_empty()) {
        // They asked for a language: Bot writes it, or English when it
        // doesn't write that one.
        return at(of_locale(tag).unwrap_or_default(), Source::Key);
    }
    if let Some(lang) = of_written(read.written) {
        return at(lang, Source::Written);
    }
    if let Some(lang) = read.mac.and_then(of_locale) {
        return at(lang, Source::Mac);
    }
    Reader::default()
}

/// The reader's language in the app: the `lang:user` key, the user's
/// recent questions to Bot, the Mac's locale. Read from the store (what
/// the user told Bot, their own words to it) and the system's settings;
/// nothing else.
#[must_use]
pub fn of_app(state: &crate::state::AppState) -> Reader {
    let mut key: Option<String> = None;
    let mut written: Vec<String> = Vec::new();
    if let Ok(storage) = state.storage.lock() {
        key = crate::features::bot::memory::kept_lang(&storage);
        if let Ok(page) = storage.chat().page(None, 30) {
            written = page
                .turns
                .into_iter()
                .filter(|t| !t.redacted && !t.question.trim().is_empty())
                .map(|t| t.question)
                .collect();
        }
    }
    let mac = crate::features::bot::environment::locale().map(|l| l.id.clone());
    resolve(&Read {
        key: key.as_deref(),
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

    /// The order: the key they asked for, then their questions, then the
    /// Mac; a language Bot doesn't write is English.
    #[test]
    fn the_reader_is_read_in_its_order() {
        let english = lines(&["what needs me right now", "which account has room left"]);
        let german = lines(&[
            "was braucht mich gerade",
            "wie viel hab ich noch bei fernleaf",
            "what needs me",
        ]);
        // The key wins over their questions and the Mac.
        let all = Read {
            key: Some("de"),
            written: &english,
            mac: Some("en_US"),
        };
        assert_eq!(
            resolve(&all),
            Reader {
                lang: BotLang::De,
                source: Source::Key
            }
        );
        assert_eq!(
            resolve(&Read {
                key: Some("en"),
                written: &german,
                mac: Some("de_DE"),
            }),
            Reader {
                lang: BotLang::En,
                source: Source::Key
            }
        );
        assert_eq!(
            resolve(&Read {
                key: Some("de-AT"),
                ..Read::default()
            })
            .lang,
            BotLang::De
        );
        // No key: their questions.
        assert_eq!(
            resolve(&Read {
                key: None,
                written: &german,
                mac: Some("en_US"),
            }),
            Reader {
                lang: BotLang::De,
                source: Source::Written
            }
        );
        // Nothing they said: the Mac.
        assert_eq!(
            resolve(&Read {
                mac: Some("de_DE"),
                ..Read::default()
            }),
            Reader {
                lang: BotLang::De,
                source: Source::Mac
            }
        );
        assert_eq!(resolve(&Read::default()), Reader::default());
        // A language Bot doesn't write is English: a kept tag (it still
        // wins, so their German questions don't override what they
        // asked for) and the Mac's.
        assert_eq!(
            resolve(&Read {
                key: Some("fr"),
                written: &german,
                mac: Some("de_DE"),
            }),
            Reader {
                lang: BotLang::En,
                source: Source::Key
            }
        );
        assert_eq!(
            resolve(&Read {
                mac: Some("fr_FR"),
                ..Read::default()
            }),
            Reader::default(),
        );
        // A blank key is no key.
        assert_eq!(
            resolve(&Read {
                key: Some(" "),
                written: &german,
                mac: None,
            })
            .source,
            Source::Written
        );
    }

    /// The key is read from the store as the runtime reads it: no key,
    /// their questions and the Mac decide; kept, it decides.
    #[test]
    fn the_app_reads_the_kept_key() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().to_path_buf());
        assert_ne!(of_app(&state).source, Source::Key);
        let world = crate::features::bot::world::gather(&state).unwrap();
        crate::features::bot::memory::remember_lang(&state, &world, "de", "t1")
            .unwrap()
            .unwrap();
        assert_eq!(
            of_app(&state),
            Reader {
                lang: BotLang::De,
                source: Source::Key
            }
        );
        assert_eq!(of_locale("de-AT"), Some(BotLang::De));
    }
}
