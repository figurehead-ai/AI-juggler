//! 0.5.10 (run 10 of the real-model gate, 21 and 131): a branch or a
//! message's author is said only as OUR lines give it.
//!
//! - **Branch** (21: "started 6:55 AM in the “Work” branch" where the
//!   line says "on branch “main”, in “Work”", the Account): a branch
//!   named is one our lines say; a record of another kind called a
//!   branch, or any branch named where no line says one, goes back.
//! - **Author** (131: "the last message in the “Team” pool was from the
//!   agent who … opened PR 12" where nothing given said who wrote it):
//!   who wrote the newest message is one our lines name ("newest message
//!   from “api”", "The newest message: api wrote in …"); with none, it
//!   isn't said.
//!
//! Facts against our lines (D-188): a draft that names no branch, or
//! says nothing of who wrote a message, is never judged.

use crate::features::bot::check::{quote_segments, quoted, words};

/// What a sentence said against our lines: the sentence, and what our
/// lines hold (or that they hold nothing of it).
pub(super) struct Stated {
    /// The sentence.
    pub said: String,
    /// Our lines' words for it.
    pub line: String,
}

/// The branches our lines name ("on branch “main”").
fn branches(given: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (name, after) in quote_segments(given).windows(2).filter_map(|w| {
        let [(_, before), (Some(name), _)] = w else {
            return None;
        };
        Some((name.clone(), before.clone()))
    }) {
        if after.trim_end().to_lowercase().ends_with("branch") && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// The branch names `text` says: a quoted name before or after "branch",
/// or a bare word before it that our lines quote as a record's name.
fn branches_said(text: &str, records: &[String]) -> Vec<String> {
    let segments = quote_segments(text);
    let mut out = Vec::new();
    for (at, (name, after)) in segments.iter().enumerate() {
        let Some(name) = name else { continue };
        let before = at
            .checked_sub(1)
            .and_then(|b| segments.get(b))
            .map_or("", |(_, before)| before.as_str());
        let follows = words(after).first().is_some_and(|w| w == "branch");
        let leads = words(before).last().is_some_and(|w| w == "branch");
        // "on branch “main”, not the “dev” branch" says no "dev".
        let denied = words(before)
            .iter()
            .rev()
            .take(3)
            .any(|w| matches!(w.as_str(), "not" | "no" | "isn't" | "never"));
        // 0.5.10 (run 11: "on branch “main,”" and "“main.”", the
        // sentence's comma or stop inside the quotes): the name, without
        // the punctuation that ends a clause.
        if (follows || leads) && !denied {
            out.push(
                name.trim_end_matches(['.', ',', ';', ':', '!', '?'])
                    .to_owned(),
            );
        }
    }
    let said = words(&crate::features::bot::check::split_quotes(text).1);
    for pair in said.windows(2) {
        if pair[1] == "branch"
            && let Some(record) = records.iter().find(|r| r.to_lowercase() == pair[0])
        {
            out.push(record.clone());
        }
    }
    out
}

/// Who our lines say wrote a newest message (and each before it), and
/// whether one says there are none.
fn authors(given: &str) -> (Vec<String>, bool) {
    let mut out = Vec::new();
    let mut none = false;
    for line in given.lines() {
        for (at, _) in line.match_indices("newest message from ") {
            out.extend(quoted(&line[at..]).into_iter().take(1));
        }
        for lead in ["The newest message: ", "Before it: "] {
            for (at, _) in line.match_indices(lead) {
                if let Some((who, _)) = line[at + lead.len()..].split_once(" wrote in ") {
                    out.push(who.trim().to_owned());
                }
            }
        }
        none |= line.contains("no messages") || line.contains("No message has been sent");
    }
    (out, none)
}

/// Each pool our lines give a newest message, with who wrote it: the
/// last name quoted before "newest message from" on its line ("pool
/// “Team” \[r1\], …, newest message from “api”", "“Team”: newest message
/// from “api”").
fn pools_written(given: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in given.lines() {
        for (at, _) in line.match_indices("newest message from ") {
            let pool = quoted(&line[..at]).into_iter().next_back();
            let writer = quoted(&line[at..]).into_iter().next();
            if let (Some(pool), Some(writer)) = (pool, writer) {
                out.push((pool, writer));
            }
        }
    }
    out
}

/// The names `text` quotes when it says there are no messages ("no
/// messages have been sent", "has no messages"); `None` when it doesn't.
fn said_empty(text: &str) -> Option<Vec<String>> {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let empty = [
        "no messages",
        "no message",
        "not any messages",
        "keine nachricht",
    ]
    .iter()
    .any(|p| lower.contains(p));
    empty.then(|| quoted(text))
}

/// The words of `text` saying who wrote its newest message: after "from"
/// or "by", or before "wrote"; `None` when it says nothing of that.
fn author_said(text: &str) -> Option<String> {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let said = words(&lower);
    let message = said.iter().any(|w| w == "message" || w == "messages");
    let newest = said
        .iter()
        .any(|w| matches!(w.as_str(), "last" | "latest" | "newest" | "recent"));
    if !(message && newest) {
        return None;
    }
    let clause_end = |s: &str| s.find([',', ';', '.']).unwrap_or(s.len());
    for lead in [" was from ", " is from ", " came from ", " from ", " by "] {
        if let Some(at) = lower.find(lead) {
            let rest = lower[at + lead.len()..].trim_start_matches(['\u{201c}', '"']);
            let segment = &rest[..clause_end(rest).min(rest.len())];
            // "from 18 minutes ago", "from today": a time, not a writer.
            // "from the “Team” pool": a place, not a writer.
            let first = words(segment).into_iter().next()?;
            if first.parse::<u64>().is_ok()
                || matches!(first.as_str(), "today" | "yesterday" | "earlier" | "this")
                || crate::features::ai::kinds::named(&words(segment))
                    .contains(&crate::features::ai::kinds::Kind::Pool)
            {
                return None;
            }
            return Some(segment.trim().to_owned());
        }
    }
    let at = lower.find(" wrote")?;
    let head = &lower[..at];
    let start = head.rfind([',', ';', ':']).map_or(0, |p| p + 1);
    Some(head[start..].trim().to_owned())
}

/// The first sentence of `sentences` naming a branch or a message's
/// writer otherwise than our lines in `given`.
pub(super) fn against<'a>(
    sentences: impl IntoIterator<Item = &'a str>,
    given: &str,
) -> Option<Stated> {
    let ours = branches(given);
    let records: Vec<String> = quoted(given)
        .into_iter()
        .filter(|r| !ours.contains(r) && r.chars().count() >= 2)
        .collect();
    let (writers, none) = authors(given);
    let written = pools_written(given);
    sentences.into_iter().find_map(|text| {
        let stated = |line: String| {
            Some(Stated {
                said: text.trim().to_owned(),
                line,
            })
        };
        if let Some(wrong) = branches_said(text, &records)
            .into_iter()
            .find(|said| !ours.iter().any(|b| b == said))
        {
            return stated(if ours.is_empty() {
                format!(
                    "nothing you were given says a branch called \u{201c}{wrong}\u{201d}; no branch is given"
                )
            } else {
                let given: Vec<String> = ours
                    .iter()
                    .map(|b| format!("branch \u{201c}{b}\u{201d}"))
                    .collect();
                format!(
                    "the lines you were given say {}, and \u{201c}{wrong}\u{201d} is no branch",
                    given.join(" and ")
                )
            });
        }
        // 0.5.10 (run 11, 132: "In the “Release” pool, no messages have
        // been sent yet." of a pool our lines give a newest message): no
        // messages is said only of a pool whose line names none.
        if let Some((pool, writer)) = said_empty(text).and_then(|named| {
            written
                .iter()
                .find(|(pool, _)| named.iter().any(|n| n.eq_ignore_ascii_case(pool)))
        }) {
            return stated(format!(
                "the line you were given says \u{201c}{pool}\u{201d}'s newest message is from \u{201c}{writer}\u{201d}"
            ));
        }
        let said = author_said(text)?;
        let named = writers.iter().any(|w| {
            let w = w.to_lowercase();
            words(&said).join(" ").contains(&words(&w).join(" "))
        });
        let no_one = words(&said)
            .iter()
            .any(|w| matches!(w.as_str(), "nobody" | "none" | "no"));
        if named || (none && no_one) {
            return None;
        }
        stated(match (writers.first(), none) {
            (Some(writer), _) => format!(
                "the line you were given says the newest message is from \u{201c}{writer}\u{201d}"
            ),
            (None, true) => "the line you were given says there are no messages".to_owned(),
            (None, false) => {
                "nothing you were given says who wrote it: read the pool's messages first, or say you haven't read them".to_owned()
            }
        })
    })
}
