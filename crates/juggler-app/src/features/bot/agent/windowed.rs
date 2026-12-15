//! 0.5.10 (run 10 of the real-model gate, 241 in the memory set: "This
//! week, “Work” has hit its usage limit 7 times over 5 days since 3
//! December" where our line says "7 times on 5 days since 3 Dec, 3 of
//! them on 3 days in the last 7 days"): a count said over a time window
//! is held to OUR line's count for that window, never another window's.
//!
//! The windows our lines give a count for: the last 7 days ("3 of them …
//! in the last 7 days", "once … in the last 7 days", "none in the last 7
//! days") and since a day ("7 times on 5 days since 3 Dec"). A sentence
//! naming one of them ("this week", "in the last 7 days", "since 3
//! December") and saying how many times must say our count for it among
//! its counts. A sentence with no window, or no count, isn't judged; one
//! quoting a name is held to our lines about that name only.

use crate::features::bot::check::{number_word, quoted, words};

/// What a sentence said against a windowed count of ours.
pub(super) struct Miscounted {
    /// The sentence.
    pub said: String,
    /// Our line's words for that window.
    pub line: String,
}

/// A sentence's words for the last 7 days.
const WEEK: [&str; 8] = [
    "this week",
    "in the last 7 days",
    "in the last seven days",
    "in the past 7 days",
    "in the past seven days",
    "the past week",
    "in the last week",
    "over the last week",
];

/// One windowed count of ours: the line it is in, its words, its count.
struct Ours<'g> {
    line: &'g str,
    words: String,
    count: u64,
    /// For a since-window: the day and the month's first three letters.
    since: Option<(u64, String)>,
}

/// How many times `text` says: "7 times", "once", "twice", "three times",
/// "3 of them".
fn times_said(text: &str) -> Vec<u64> {
    let said = words(text);
    let mut out = Vec::new();
    for (at, word) in said.iter().enumerate() {
        let n = match word.as_str() {
            "once" => Some(1),
            "twice" => Some(2),
            w if matches!(said.get(at + 1).map(String::as_str), Some("times" | "time"))
                || (said.get(at + 1).is_some_and(|n| n == "of")
                    && said.get(at + 2).is_some_and(|n| n == "them")) =>
            {
                w.parse().ok().or_else(|| number_word(w))
            }
            _ => None,
        };
        out.extend(n);
    }
    out
}

/// The clause of `line` that ends at `at`: back to a comma, a semicolon
/// or a bracket.
fn clause_before(line: &str, at: usize) -> &str {
    let head = &line[..at];
    let start = head.rfind([',', ';', '(']).map_or(0, |p| p + 1);
    head[start..].trim()
}

/// Our windowed counts in `given`.
fn ours(given: &str) -> Vec<Ours<'_>> {
    let mut out = Vec::new();
    for line in given.lines() {
        for (at, _) in line.match_indices("in the last 7 days") {
            let clause = clause_before(line, at);
            if clause.contains("at least") {
                continue;
            }
            let said = words(clause);
            let count = match said.first().map(String::as_str) {
                Some("none") => Some(0),
                // "all of them": the span's own count.
                Some("all") => times_said(&line[..at]).first().copied(),
                Some(first) => times_said(clause)
                    .first()
                    .copied()
                    .or_else(|| first.parse().ok()),
                None => None,
            };
            if let Some(count) = count {
                out.push(Ours {
                    line,
                    words: format!("{clause} in the last 7 days"),
                    count,
                    since: None,
                });
            }
        }
        for (at, _) in line.match_indices(" since ") {
            let clause = clause_before(line, at);
            let Some(&count) = times_said(clause).last() else {
                continue;
            };
            let after = words(&line[at..]);
            let (Some(day), Some(month)) = (
                after.get(1).and_then(|d| d.parse::<u64>().ok()),
                after.get(2).filter(|m| m.len() >= 3),
            ) else {
                continue;
            };
            out.push(Ours {
                line,
                words: format!("{clause} since {day} {}", after[2]),
                count,
                since: Some((day, month[..3].to_owned())),
            });
        }
    }
    out
}

/// The first sentence of `sentences` whose windowed count isn't our
/// line's for that window.
pub(super) fn against<'a>(
    sentences: impl IntoIterator<Item = &'a str>,
    given: &str,
) -> Option<Miscounted> {
    let all = ours(given);
    if all.is_empty() {
        return None;
    }
    sentences.into_iter().find_map(|text| {
        let said = times_said(text);
        if said.is_empty() {
            return None;
        }
        let lower = format!(" {} ", words(text).join(" "));
        let week = WEEK.iter().any(|w| lower.contains(&format!(" {w} ")));
        let since = lower.find(" since ").and_then(|at| {
            let after: Vec<&str> = lower[at..].split_whitespace().collect();
            let day = after.get(1)?.parse::<u64>().ok()?;
            let month = after.get(2).filter(|m| m.len() >= 3)?;
            Some((day, month[..3].to_owned()))
        });
        // A sentence quoting a name is held to our lines about it.
        let names = quoted(text);
        let about = |ours: &&Ours<'_>| {
            names.is_empty()
                || names
                    .iter()
                    .any(|n| ours.line.contains(&format!("\u{201c}{n}\u{201d}")))
        };
        let windowed: Vec<&Ours<'_>> = all
            .iter()
            .filter(about)
            .filter(|o| match &o.since {
                None => week,
                Some(day) => since.as_ref() == Some(day),
            })
            .collect();
        for window in [true, false] {
            let held: Vec<&&Ours<'_>> = windowed
                .iter()
                .filter(|o| o.since.is_none() == window)
                .collect();
            if !held.is_empty() && !held.iter().any(|o| said.contains(&o.count)) {
                return Some(Miscounted {
                    said: text.trim().to_owned(),
                    line: held[0].words.clone(),
                });
            }
        }
        None
    })
}
