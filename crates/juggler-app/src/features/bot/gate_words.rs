//! 0.5.6: the real-model gate's word checks (test-only), kept from the
//! single-shot general answer they once guarded: whether a reply is in
//! German, echoes a reply format, or names records it didn't read. The
//! capability matrix's scorer ([`super::matrix_score`],
//! [`super::matrix_facts`]) reads every loop answer with them.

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

/// The reply format's own field names: a sentence that echoes one
/// ("… with a clear name. `About_their_work`: I'll look in their records.")
/// is the format talking, never shown.
const PROTOCOL: &[&str] = &[
    "about_their_work",
    "sentences",
    "records",
    "text",
    "get_record",
    "search_records",
    "session_turns",
    "cites",
];

/// Whether `sentence` echoes the reply format, in any case: a JSON brace,
/// a field in quotes (`"records": [1]`), a field with an underscore and a
/// colon (`about_their_work: true`), or a sentence that starts with a
/// field and a colon ("Sentences: none."). A plain word that is also a
/// field ("I'll look in your records: 3 sessions") stays.
#[must_use]
pub fn echoes_protocol(sentence: &str) -> bool {
    let lower = sentence.to_lowercase();
    if lower.contains("about_their_work") || lower.contains("{\"") || lower.contains("\"}") {
        return true;
    }
    PROTOCOL.iter().any(|field| {
        lower.match_indices(field).any(|(at, _)| {
            let before = lower[..at].chars().next_back();
            let after = lower[at + field.len()..].trim_start_matches(['"', '\'', ' ']);
            let named =
                after.starts_with(':') && (field.contains('_') || lower[..at].trim().is_empty());
            !before.is_some_and(char::is_alphanumeric) && (named || before == Some('"'))
        })
    })
}

/// Whether any sentence of `text` echoes the reply format.
#[must_use]
pub fn has_protocol(text: &str) -> bool {
    without_protocol(text) != text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` without the sentences that echo the reply format.
#[must_use]
pub fn without_protocol(text: &str) -> String {
    sentences(text)
        .into_iter()
        .filter(|sentence| !echoes_protocol(sentence) && !says_nothing(sentence))
        .map(without_filler)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// J22's follow-up (the coordinator's read): words that add nothing to a
/// reply ("7 processes are left behind, as stated in the data.").
const FILLER: &[&str] = &[
    ", as stated in the data",
    " as stated in the data",
    ", according to the data",
    " according to the data",
    ", as shown in the data",
    " as shown in the data",
    ", based on the data provided",
    " based on the data provided",
    ", based on the provided data",
    " based on the provided data",
    ", as per the data",
    " as per the data",
    " unless turned on",
    " unless it is turned on",
];

/// Sentences that say nothing the reads hold, only how a setting or the
/// picture works ("The setting is not active.", "This Mac is a rack.").
const SAYS_NOTHING: &[&str] = &[
    "the setting is not active",
    "the system is set to",
    "unless action is taken",
    "is a rack",
    // The general reply's own promise, kept after a read answered it.
    "i'll look in their records",
    "i\u{2019}ll look in their records",
    "i will look in their records",
    "in ihren einträgen nach",
];

/// `sentence` without [`FILLER`].
fn without_filler(sentence: &str) -> String {
    let mut out = sentence.to_owned();
    for filler in FILLER {
        while let Some(i) = out.to_lowercase().find(filler) {
            out.replace_range(i..i + filler.len(), "");
        }
    }
    out
}

/// Whether `sentence` is one of [`SAYS_NOTHING`].
fn says_nothing(sentence: &str) -> bool {
    let lower = sentence.to_lowercase();
    SAYS_NOTHING.iter().any(|s| lower.contains(s))
}

/// J22's follow-up ("'web-app PR 7' and another one" merged, though only
/// PR 7 was): a reply that speaks of a record it doesn't name ("another
/// one", "one other", "and others", "and a few more", German "und
/// weitere", "und ein weiterer"). A number of more ("and 6 more", code's
/// own list) is the count check's: it holds its counts.
#[must_use]
pub fn names_unnamed(text: &str) -> bool {
    let said = super::check::words(text);
    let at = |i: usize| said.get(i).map_or("", String::as_str);
    (0..said.len()).any(|i| {
        let (a, b, c) = (at(i), at(i + 1), at(i + 2));
        (a == "another" && matches!(b, "one" | ""))
            || (a == "one" && b == "other")
            || (a == "and" && matches!(b, "others" | "another"))
            || (a == "and"
                && matches!(b, "several" | "some" | "a" | "few")
                && matches!(c, "more" | "others" | "few"))
            || (matches!(a, "und" | "noch") && b == "weitere")
            || (matches!(a, "und" | "noch")
                && matches!(b, "ein" | "eine" | "einer")
                && matches!(
                    c,
                    "weiterer" | "weitere" | "weiteres" | "anderer" | "andere"
                ))
    })
}

/// `text`'s sentences, each with its end mark and the space after it.
fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest
            .char_indices()
            .find(|&(i, c)| {
                matches!(c, '.' | '!' | '?' | '\n')
                    && rest[i + c.len_utf8()..]
                        .chars()
                        .next()
                        .is_none_or(char::is_whitespace)
            })
            .map_or(rest.len(), |(i, c)| i + c.len_utf8());
        out.push(&rest[..end]);
        rest = &rest[end..];
    }
    out
}
