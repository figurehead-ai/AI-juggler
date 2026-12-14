//! 0.5.9 (the coordinator's ruling: the answer check never cuts inside a
//! sentence): the Check step's mends that keep a sentence whole. A quoted
//! name takes its cited row's spelling ([`spelled_as_rows`]); where an
//! answer was read from comes off its end ([`without_a_pipeline_source`]);
//! a sentence that leans on the one before it is known ([`leans_back`]).
//!
//! 0.5.9: the 0.5.7 row-label cut (a session's pasted label taken out of
//! the words, the sentence rebuilt around the gap) is gone: it left
//! fragments ("… is the one named as it is …", the misses audit's 228).

/// 0.5.9 (AJ-E3866, the 0.5.8 gate's #133, #135, #195: "“Work” is out of
/// usage" for the Account "work", beside one named "Work"): a quoted name
/// that differs from a cited row's name only in letter case takes the
/// row's own spelling. Only when one cited name matches that way and none
/// matches exactly; a name that differs in more is the cite check's.
pub(super) fn spelled_as_rows(text: &str, cited: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((open_at, open)) = rest
        .char_indices()
        .find(|(_, c)| matches!(c, '\u{201c}' | '\u{201e}' | '"'))
    {
        let after = &rest[open_at + open.len_utf8()..];
        let close = after.find(|c: char| match open {
            '\u{201e}' => matches!(c, '\u{201c}' | '\u{201d}'),
            '"' => c == '"',
            _ => c == '\u{201d}',
        });
        let Some(close) = close else {
            break;
        };
        out.push_str(&rest[..open_at + open.len_utf8()]);
        let inner = &after[..close];
        let name = inner
            .trim()
            .trim_end_matches([',', '.', ';', ':', '!', '?'])
            .trim_end();
        let exact = cited.contains(&name);
        let mut by_case: Vec<&str> = cited
            .iter()
            .copied()
            .filter(|title| *title != name && title.to_lowercase() == name.to_lowercase())
            .collect();
        by_case.dedup();
        match (exact, by_case.as_slice()) {
            (false, [title]) if !name.is_empty() => out.push_str(&inner.replacen(name, title, 1)),
            _ => out.push_str(inner),
        }
        rest = &after[close..];
    }
    out.push_str(rest);
    out
}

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

/// 0.5.9 (the misses audit, 220: "The pool “Release” has the most tasks
/// among the 5 pools, as shown in the records." went back as a hedge, and
/// two right drafts were lost): a sentence whose tail only says where it
/// was read from (", as shown in the records", ", according to the
/// results", ", based on what I read") while the rest says something:
/// the rest, ended as a sentence. `None` otherwise.
pub(super) fn without_a_pipeline_source(text: &str) -> Option<String> {
    const JOINS: [&str; 8] = [
        ", as shown in ",
        " as shown in ",
        ", as shown by ",
        ", according to ",
        ", based on ",
        ", as per ",
        ", per ",
        ", as listed in ",
    ];
    let lower = text.to_lowercase();
    let at = JOINS.iter().filter_map(|join| lower.find(join)).min()?;
    let (said, source) = text.split_at(at);
    let said = said.trim_end_matches([',', ' ']);
    let source_lower = source.to_lowercase();
    let only_source = super::fields::speaks_of_the_pipeline(source)
        || [
            "results",
            "context",
            "what i read",
            "what i was given",
            "my reads",
        ]
        .iter()
        .any(|w| source_lower.contains(w));
    (only_source && !said.is_empty() && !super::fields::speaks_of_the_pipeline(said))
        .then(|| format!("{said}."))
}

#[cfg(test)]
mod tests {
    /// 0.5.9 (AJ-E3866): a quoted name a cited row spells otherwise only in
    /// case takes the row's spelling; an exact one, an unsure one and a
    /// name differing in more are left as written.
    #[test]
    fn a_quoted_name_takes_its_cited_rows_spelling() {
        use super::spelled_as_rows;
        assert_eq!(
            spelled_as_rows("\u{201c}Work\u{201d} is out of usage.", &["work"]),
            "\u{201c}work\u{201d} is out of usage."
        );
        assert_eq!(
            spelled_as_rows("The account \u{201c}Work.\u{201d}", &["work"]),
            "The account \u{201c}work.\u{201d}"
        );
        // Both cited: the one written exactly is meant.
        assert_eq!(
            spelled_as_rows("\u{201c}Work\u{201d} is out of usage.", &["work", "Work"]),
            "\u{201c}Work\u{201d} is out of usage."
        );
        // Not only case: the check's to judge.
        assert_eq!(
            spelled_as_rows("\u{201c}Works\u{201d} is out.", &["work"]),
            "\u{201c}Works\u{201d} is out."
        );
        // German quotes too.
        assert_eq!(
            spelled_as_rows("\u{201e}Arbeit\u{201c} ist voll.", &["arbeit"]),
            "\u{201e}arbeit\u{201c} ist voll."
        );
    }

    /// 0.5.9 (the misses audit, 220): where a sentence was read from
    /// comes off its end; a sentence that is only that, or names a source
    /// that is the user's thing, is left as it is.
    #[test]
    fn where_it_was_read_from_comes_off_the_end() {
        use super::without_a_pipeline_source;
        assert_eq!(
            without_a_pipeline_source(
                "The pool \u{201c}Release\u{201d} has the most tasks among the 5 pools, as shown in the records."
            )
            .as_deref(),
            Some("The pool \u{201c}Release\u{201d} has the most tasks among the 5 pools.")
        );
        assert_eq!(
            without_a_pipeline_source("Two tasks are blocked, according to the results.")
                .as_deref(),
            Some("Two tasks are blocked.")
        );
        assert_eq!(
            without_a_pipeline_source("It runs as shown in its settings, based on your plan."),
            None
        );
        assert_eq!(without_a_pipeline_source("Two tasks are blocked."), None);
    }
}
