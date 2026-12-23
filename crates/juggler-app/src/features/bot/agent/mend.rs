//! 0.5.9 (the coordinator's ruling: the answer check never cuts inside a
//! sentence): the Check step's mends that keep a sentence whole. A quoted
//! name takes its cited row's spelling ([`spelled_as_rows`]); where an
//! answer was read from comes off its end ([`without_a_pipeline_source`]);
//! a sentence that leans on the one before it is known ([`leans_back`]).
//!
//! 0.5.9: the 0.5.7 row-label cut (a session's pasted label taken out of
//! the words, the sentence rebuilt around the gap) is gone: it left
//! fragments ("… is the one named as it is …", the misses audit's 228).

/// A sentence opening on a word that points back ("It", "They", "This
/// one"): it says nothing without the sentence before it, so it goes
/// when that one went.
pub(super) fn leans_back(text: &str) -> bool {
    let first = text
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .replace('\u{2019}', "'")
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
        .to_lowercase();
    matches!(
        first.as_str(),
        "it" | "it's"
            | "its"
            | "they"
            | "they're"
            | "their"
            | "them"
            | "this"
            | "that"
            | "these"
            | "those"
            | "he"
            | "she"
            | "es"
            | "sie"
            | "dies"
            | "das"
    )
}

#[cfg(test)]
mod tests {}
