//! 0.5.10 (run 9, 227: "what did I ask you to remember?" answered "You
//! asked to remember something, but you haven't specified what" while
//! the context said "You have told Bot nothing to remember yet"): a claim
//! that the user asked or told Bot to keep something. The check holds it
//! to Bot's memory as code read it (`CheckCx::told`), never to the words
//! alone: with something told, the claim stands.

use crate::features::bot::check::words;

/// What the user is said to have done ("you asked", "you told me").
const ASKED: [&str; 7] = [
    "asked",
    "told",
    "wanted",
    "said",
    "requested",
    "mentioned",
    "gave",
];

/// What they are said to have asked Bot to do with it.
const KEEP: [&str; 6] = ["remember", "keep", "note", "save", "memorize", "store"];

/// A clause with one of these says what isn't so, or asks: left alone
/// ("You haven't told me anything to remember yet", "you asked what you
/// told me to remember").
const LEFT: [&str; 10] = [
    "not", "never", "nothing", "no", "none", "what", "which", "whether", "how", "anything",
];

/// Whether `text` says the user asked or told Bot to keep something: in a
/// clause with no negation and no question in it, "you" (or "you've"),
/// at most two helping words, a past form of asking, then a keeping word
/// within four words.
#[must_use]
pub(super) fn claims_told(text: &str) -> bool {
    let (_, own) = crate::features::bot::check::split_quotes(text);
    own.split([',', ';', ':', '.', '\u{2014}'])
        .flat_map(|c| c.split(" but "))
        .any(|clause| {
            let said = words(clause);
            if said
                .iter()
                .any(|w| w.ends_with("n't") || LEFT.contains(&w.as_str()))
            {
                return false;
            }
            said.iter().enumerate().any(|(at, w)| {
                matches!(w.as_str(), "you" | "you've" | "you'd")
                    && said
                        .iter()
                        .skip(at + 1)
                        .take(3)
                        .position(|v| ASKED.contains(&v.as_str()))
                        .is_some_and(|by| {
                            said.iter()
                                .skip(at + 2 + by)
                                .take(4)
                                .any(|k| KEEP.iter().any(|keep| k.starts_with(keep)))
                        })
            })
        })
}

#[cfg(test)]
mod tests {
    use super::claims_told;

    /// Run 9's words, and the claim said otherwise, are claims; a denial,
    /// an offer and the question said back are not.
    #[test]
    fn a_claim_that_the_user_asked_to_keep_something() {
        for claim in [
            "You asked to remember something, but you haven't specified what to remember.",
            "You told me to remember that you review PRs in the morning.",
            "Earlier you've asked me to keep a note of it.",
        ] {
            assert!(claims_told(claim), "{claim}");
        }
        for not in [
            "You haven't told me anything to remember yet.",
            "You have told Bot nothing to remember yet; my memory is empty.",
            "You asked what you told me to remember: nothing so far.",
            "Say \u{201c}remember that I review PRs in the morning\u{201d} and I'll keep it.",
            "You can ask me to remember things.",
            "You asked about your sessions; 2 are open.",
        ] {
            assert!(!claims_told(not), "{not}");
        }
    }
}
