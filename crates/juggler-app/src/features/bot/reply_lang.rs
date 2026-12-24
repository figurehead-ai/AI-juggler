//! 0.5.7 (class E, must 27): whether a reply is in German, read by its own
//! words. Bot's answer check sends back an English reply to a German
//! question with it; the real-model gate's scorer reads loop answers with
//! it too (the test-only gate words re-export it).

use super::dto::BotLang;

/// Whether `word` (lower case) is one of German's own words.
#[must_use]
pub fn is_german_word(word: &str) -> bool {
    (word != "was" && super::question::GERMAN.contains(&word))
        || matches!(
            word,
            "sie" | "wurde" | "wurden" | "nach" | "bei" | "eines" | "einem"
        )
}

/// `text` without what it quotes (names, an agent's words).
#[must_use]
pub fn unquoted(text: &str) -> String {
    text.split(['\u{201c}', '\u{201d}', '\u{201e}', '"'])
        .step_by(2)
        .collect::<Vec<_>>()
        .join(" ")
}

/// English's own words: none of them German too ("was", "die", "in",
/// "an", "so" are left out).
const ENGLISH_OWN: &[&str] = &[
    "i", "i'm", "i've", "you", "your", "you're", "the", "is", "are", "have", "has", "had", "that",
    "there", "this", "these", "those", "and", "of", "with", "for", "it", "its", "they", "their",
    "were", "found", "which", "what", "from", "at", "on", "to", "be", "been", "not", "can", "will",
    "would", "should", "my", "me", "we", "our", "running",
];

/// Run 11 ("I have found that there are 2 laufende Subagenten: “api” und
/// “web.”", read as German by the recognizer and by "und"): whether more
/// of `text`'s own words (quotes left out) are English's than German's.
/// A draft judged by its own words, never against an earlier one.
#[must_use]
pub fn mostly_english(text: &str) -> bool {
    let words = super::check::words(&unquoted(text));
    let english = words
        .iter()
        .filter(|w| ENGLISH_OWN.contains(&w.as_str()))
        .count();
    let german = words.iter().filter(|w| is_german_word(w)).count();
    english > german
}

/// Whether `text` is German, as the question's language is read (a short
/// reply of names only counts as either). 0.5.7: the fallback where the
/// engine has no language recognizer (`agent::sense`).
#[must_use]
pub fn in_german(text: &str) -> bool {
    let unquoted = unquoted(text);
    // A German reply keeps English labels as they are read ("Quiet
    // hours: 10 PM to 7 AM"): two German words of its own make it German.
    let german = super::check::words(&unquoted)
        .iter()
        .filter(|w| is_german_word(w))
        .count();
    unquoted.split_whitespace().count() < 4
        || ((german >= 2 || super::question::language(&unquoted) == BotLang::De)
            && !mostly_english(text))
}
