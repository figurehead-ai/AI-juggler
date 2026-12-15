//! 0.5.10 (run 8, 14: "Find the app called web." answered "I found the
//! following records for the app called "web": …"; 55: "Find the reminder
//! called web." answered "I found the reminder called “web.”"): a record
//! said to be called something, held to the complete listing of its kind
//! the step was given. A provable fault (it runs in the fallback too):
//! "the app called “web”", said found or as there, when every one of the
//! user's Apps was listed and none is called that. A denial ("No app is
//! called “web”"), a kind with no complete listing, and a name a listed
//! record holds as a part ("Work" of "claude-code CLI · Work") stand.

use crate::features::bot::agent::read_back::figures::singular;

/// A sentence with one of these denies; it is left alone.
const DENIES: [&str; 18] = [
    "no", "not", "none", "never", "nothing", "isn't", "aren't", "doesn't", "don't", "didn't",
    "couldn't", "can't", "cannot", "wasn't", "there's", "neither", "nor", "without",
];

/// The names the complete listing of `noun`'s kind in `given` holds, or
/// `None` when no such listing names every one ("and 3 more", "their
/// names aren't kept").
fn listed_names(given: &str, noun: &str) -> Option<Vec<String>> {
    let noun = singular(noun);
    given.lines().find_map(|line| {
        let (_, rest) = line.split_once("Every one of your ")?;
        let kind = rest.split_whitespace().next()?;
        if singular(kind) != noun || !rest.contains("complete: ") {
            return None;
        }
        let (_, names) = rest.split_once("): ")?;
        let (names, _) = names.split_once("; no other ")?;
        Some(
            crate::features::bot::check::quoted(names)
                .into_iter()
                .collect(),
        )
    })
}

/// The first "<kind> called “X”" in `text` (said found, or as there) of
/// a kind whose complete listing in `given` holds no record called X:
/// the kind's word and the name.
pub(super) fn uncalled(text: &str, given: &str) -> Option<(String, String)> {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    if crate::features::bot::check::words(&lower)
        .iter()
        .any(|w| DENIES.contains(&w.as_str()))
    {
        return None;
    }
    for verb in [" called ", " named "] {
        for (at, _) in lower.match_indices(verb) {
            let noun = lower[..at]
                .split_whitespace()
                .next_back()
                .unwrap_or("")
                .trim_matches(|c: char| !c.is_alphanumeric());
            let after = text.get(at + verb.len()..).unwrap_or("").trim_start();
            let Some(name) = crate::features::bot::check::quoted(after)
                .into_iter()
                .next()
            else {
                continue;
            };
            // The quote right after the verb is the name said.
            if !after.starts_with(['\u{201c}', '"', '\u{201e}', '\u{ab}']) {
                continue;
            }
            let name = crate::features::bot::check::name_quoted(&name)
                .trim_end_matches(['.', ',', '!', '?'])
                .to_owned();
            if noun.is_empty() || name.trim().is_empty() {
                continue;
            }
            let Some(names) = listed_names(given, noun) else {
                continue;
            };
            let said = crate::features::bot::agent::given::lowered_words(&name);
            let held = names.iter().any(|n| {
                n.eq_ignore_ascii_case(&name)
                    || crate::features::bot::agent::given::lowered_words(n).contains(&said)
            });
            if !held {
                return Some((noun.to_owned(), name));
            }
        }
    }
    None
}

/// 0.5.10 (run 11, 7: "Find the account called web." answered "I found
/// the account called “team-a.” …" over "none is called “web”"): asked
/// for a record by a name no listed record of its kind holds, an answer
/// that says nothing of none being called so (no denial in it) found
/// another. The kind's word and the name asked.
pub(super) fn asked_uncalled(question: &str, text: &str, given: &str) -> Option<(String, String)> {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    if crate::features::bot::check::words(&lower)
        .iter()
        .any(|w| DENIES.contains(&w.as_str()))
    {
        return None;
    }
    let asked = question.to_lowercase();
    for verb in [" called ", " named "] {
        let Some(at) = asked.find(verb) else { continue };
        let noun = asked[..at]
            .split_whitespace()
            .next_back()
            .unwrap_or("")
            .trim_matches(|c: char| !c.is_alphanumeric());
        let name = question
            .get(at + verb.len()..)
            .unwrap_or("")
            .trim()
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_owned();
        if noun.is_empty() || name.is_empty() {
            continue;
        }
        let names = listed_names(given, noun)?;
        let said = crate::features::bot::agent::given::lowered_words(&name);
        let held = names.iter().any(|n| {
            n.eq_ignore_ascii_case(&name)
                || crate::features::bot::agent::given::lowered_words(n).contains(&said)
        });
        return (!held).then(|| (noun.to_owned(), name));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::uncalled;

    const APPS: &str = "- Every one of your Apps (read by code, complete: 4): \u{201c}claude-code CLI \u{b7} personal\u{201d}, \u{201c}claude-code CLI \u{b7} team-a\u{201d}, \u{201c}claude-code CLI \u{b7} Work\u{201d}, \u{201c}claude-code CLI \u{b7} work\u{201d}; no other Apps";
    const REMINDERS: &str =
        "- Every one of your reminders (read by code, complete: 0): none; no other reminders";

    /// Run 8's 14 and 55, word for word: a record said called a name no
    /// listed record of its kind has is a fault.
    #[test]
    fn run_8_records_called_what_none_is() {
        assert_eq!(
            uncalled(
                "I found the following records for the app called \"web\": Session: \"web \u{b7} started 1:41 AM\" \u{2014} working.",
                APPS
            ),
            Some(("app".to_owned(), "web".to_owned()))
        );
        assert_eq!(
            uncalled(
                "I found the reminder called \u{201c}web.\u{201d}",
                REMINDERS
            ),
            Some(("reminder".to_owned(), "web".to_owned()))
        );
    }

    /// A denial, a listed name (whole or a part), or a kind not listed
    /// whole stands.
    #[test]
    fn a_denial_or_a_listed_name_stands() {
        for (text, given) in [
            ("No app is called \u{201c}web\u{201d}.", APPS),
            ("There's no reminder called \u{201c}web\u{201d}.", REMINDERS),
            ("I couldn't find a reminder called web.", REMINDERS),
            (
                "The app called \u{201c}claude-code CLI \u{b7} Work\u{201d} runs two sessions.",
                APPS,
            ),
            ("The app called \u{201c}Work\u{201d} is a CLI app.", APPS),
            (
                "The session called \u{201c}web\u{201d} is working.",
                "- Every one of your sessions (read by code, complete: 3): \u{201c}api\u{201d}; and 2 more",
            ),
        ] {
            assert_eq!(uncalled(text, given), None, "{text}");
        }
    }
}
