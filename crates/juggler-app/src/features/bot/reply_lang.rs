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

/// Whether `text` is German, as the question's language is read (a short
/// reply of names only counts as either).
#[must_use]
pub fn in_german(text: &str) -> bool {
    let unquoted: String = text
        .split(['\u{201c}', '\u{201d}', '\u{201e}', '"'])
        .step_by(2)
        .collect::<Vec<_>>()
        .join(" ");
    // A German reply keeps English labels as they are read ("Quiet
    // hours: 10 PM to 7 AM"): two German words of its own make it German.
    let german = super::check::words(&unquoted)
        .iter()
        .filter(|w| is_german_word(w))
        .count();
    unquoted.split_whitespace().count() < 4
        || german >= 2
        || super::question::language(&unquoted) == BotLang::De
}
